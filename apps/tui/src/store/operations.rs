use std::ffi::OsString;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};

use super::{name, EntryKind, Store};

pub fn safe_path(path: &Path) -> Result<(), String> {
    let mut current = PathBuf::new();
    for component in path.components() {
        if matches!(component, Component::ParentDir) {
            return Err("Parent directory paths are not allowed.".into());
        }
        current.push(component);
        match std::fs::symlink_metadata(&current) {
            Ok(meta) if meta.file_type().is_symlink() => {
                return Err("Symbolic links are not allowed in store paths.".into())
            }
            Ok(meta) if !meta.is_dir() && !meta.is_file() => {
                return Err("Store paths must use regular files and directories.".into());
            }
            Ok(_) => (),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
            Err(_) => return Err("Could not inspect the store path.".into()),
        }
    }
    Ok(())
}

pub(super) fn clear_git_context(command: &mut Command) {
    for variable in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_INDEX_VERSION",
        "GIT_OBJECT_DIRECTORY",
        "GIT_COMMON_DIR",
        "GIT_NAMESPACE",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    ] {
        command.env_remove(variable);
    }
}

pub fn run(command: &mut Command, input: Option<&[u8]>) -> Result<Vec<u8>, String> {
    let mut child = command
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "Could not start the required command.".to_string())?;
    let writer = input.map(|bytes| {
        let mut stdin = child.stdin.take().unwrap();
        let bytes = bytes.to_vec();
        std::thread::spawn(move || stdin.write_all(&bytes))
    });
    let output = child
        .wait_with_output()
        .map_err(|_| "Could not wait for the command.".to_string())?;
    let written = writer
        .map(|thread| thread.join().is_ok_and(|result| result.is_ok()))
        .unwrap_or(true);
    if !output.status.success() || !written {
        return Err(
            "The command failed; no command output is shown to protect secret contents.".into(),
        );
    }
    Ok(output.stdout)
}

impl Store {
    pub(super) fn entry_path(&self, text: &str) -> Result<(OsString, PathBuf), String> {
        let native = name::decode(text);
        if name::encode(&native).as_deref() != Some(text) || text.is_empty() {
            return Err("Use a nonempty, canonically escaped entry name.".into());
        }
        let path = Path::new(&native);
        if path
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
            || path
                .components()
                .any(|part| part.as_os_str().to_string_lossy().starts_with('.'))
            || native.as_encoded_bytes().contains(&0)
            || text.split('/').any(str::is_empty)
        {
            return Err("Entry names must contain ordinary non-hidden path components.".into());
        }
        let mut encrypted = native.clone();
        encrypted.push(".gpg");
        let full = self.root.join(encrypted);
        safe_path(&full)?;
        let mut parent = full.parent();
        while let Some(folder) = parent {
            if !folder.starts_with(&self.root) {
                break;
            }
            safe_path(&folder.join(".gpg-id"))?;
            safe_path(&folder.join(".gpg-id.sig"))?;
            if folder == self.root {
                break;
            }
            parent = folder.parent();
        }
        Ok((native, full))
    }

    pub(super) fn pass_command(&self) -> Command {
        let mut command = Command::new("pass");
        clear_git_context(&mut command);
        command
            .env("PASSWORD_STORE_DIR", &self.root)
            .env_remove("PASSWORD_STORE_SIGNING_KEY");
        command
    }

    fn metadata_path(&self, text: &str) -> Result<PathBuf, String> {
        let (_, path) = self.entry_path(text)?;
        let mut file = path.into_os_string();
        file.push(".passm-type");
        let file = PathBuf::from(file);
        safe_path(&file)?;
        Ok(file)
    }

    pub fn kind(&self, text: &str) -> EntryKind {
        self.metadata_path(text)
            .ok()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .map(|kind| match kind.trim() {
                "totp" => EntryKind::Totp,
                "file" => EntryKind::File,
                _ => EntryKind::Password,
            })
            .unwrap_or(EntryKind::Password)
    }

    pub fn read(&self, text: &str) -> Result<Vec<u8>, String> {
        let (_, path) = self.entry_path(text)?;
        self.ensure_initialized()?;
        if !path.is_file() {
            return Err("Entry does not exist.".into());
        }
        run(
            Command::new("gpg")
                .args(["--quiet", "--decrypt", "--"])
                .arg(path),
            None,
        )
    }

    pub(super) fn ensure_initialized(&self) -> Result<(), String> {
        safe_path(&self.root)?;
        safe_path(&self.root.join(".gpg-id"))?;
        if !self.is_initialized() {
            return Err("Initialize the password store first.".into());
        }
        Ok(())
    }

    pub fn insert(&mut self, text: &str, bytes: &[u8], kind: EntryKind) -> Result<(), String> {
        let (_, path) = self.entry_path(text)?;
        self.ensure_initialized()?;
        if path.exists() {
            return Err("An entry already exists at that name.".into());
        }
        let metadata = self.metadata_path(text)?;
        if metadata.exists() {
            return Err("Type metadata already exists at that name.".into());
        }
        self.write_entry(text, bytes)?;
        let kind = match kind {
            EntryKind::Password => "password",
            EntryKind::Totp => "totp",
            EntryKind::File => "file",
        };
        std::fs::write(&metadata, kind)
            .map_err(|_| "Entry saved, but its type could not be saved.".to_string())?;
        self.record_types(&[&metadata]).map_err(|_| {
            "Entry and type saved, but type history could not be committed.".to_string()
        })
    }

    fn write_entry(&self, text: &str, bytes: &[u8]) -> Result<(), String> {
        let (native, _) = self.entry_path(text)?;
        self.ensure_initialized()?;
        run(
            self.pass_command()
                .args(["insert", "--multiline", "--force", "--"])
                .arg(native),
            Some(bytes),
        )
        .map(|_| ())
    }

    pub fn replace(&mut self, text: &str, bytes: &[u8]) -> Result<(), String> {
        let (_, path) = self.entry_path(text)?;
        if !path.is_file() {
            return Err("Entry does not exist.".into());
        }
        self.write_entry(text, bytes)
    }

    pub fn rename(&mut self, old: &str, new: &str) -> Result<(), String> {
        self.ensure_initialized()?;
        let (old_native, source) = self.entry_path(old)?;
        let (new_native, destination) = self.entry_path(new)?;
        if !source.is_file() {
            return Err("Entry does not exist.".into());
        }
        if destination.exists() || self.root.join(&new_native).exists() {
            return Err("An entry already exists at that name.".into());
        }
        let old_meta = self.metadata_path(old)?;
        let new_meta = self.metadata_path(new)?;
        if new_meta.exists() {
            return Err("Type metadata already exists at that name.".into());
        }
        run(
            self.pass_command()
                .args(["mv", "--"])
                .arg(old_native)
                .arg(new_native),
            None,
        )?;
        if old_meta.exists() {
            std::fs::rename(&old_meta, &new_meta)
                .map_err(|_| "Entry renamed, but its type could not be moved.".to_string())?;
            self.record_types(&[&old_meta, &new_meta]).map_err(|_| {
                "Entry and type renamed, but type history could not be committed.".to_string()
            })?;
        }
        Ok(())
    }

    fn record_types(&self, paths: &[&Path]) -> Result<(), String> {
        if !self.root.join(".git").exists() {
            return Ok(());
        }
        let relative: Vec<_> = paths
            .iter()
            .map(|path| path.strip_prefix(&self.root).map(Path::as_os_str))
            .collect::<Result<_, _>>()
            .map_err(|_| "Invalid metadata path.".to_string())?;
        run(
            self.git()?.args(["add", "--all", "--"]).args(&relative),
            None,
        )?;
        let changed = run(
            self.git()?
                .args(["diff", "--cached", "--name-only", "--"])
                .args(&relative),
            None,
        )?;
        if !changed.is_empty() {
            run(
                self.git()?
                    .args([
                        "commit",
                        "--only",
                        "--quiet",
                        "-m",
                        "Record passm entry types",
                        "--",
                    ])
                    .args(&relative),
                None,
            )?;
        }
        Ok(())
    }
}
