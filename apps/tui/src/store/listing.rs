use std::fmt;
use std::path::{Path, PathBuf};

use super::name;

#[derive(Debug)]
pub struct ListError {
    path: PathBuf,
    error: std::io::Error,
}

impl fmt::Display for ListError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "could not read the password store at {}: {}",
            name::printable_path(&self.path),
            self.error
        )
    }
}

pub fn entry_names(root: &Path) -> Result<Vec<String>, ListError> {
    let mut names = Vec::new();
    collect(root, "", &mut names)?;
    names.sort();
    Ok(names)
}

fn collect(dir: &Path, prefix: &str, names: &mut Vec<String>) -> Result<(), ListError> {
    let failed = |error| ListError {
        path: dir.to_path_buf(),
        error,
    };
    for child in std::fs::read_dir(dir).map_err(failed)? {
        let child = child.map_err(failed)?;
        let Some(file_name) = name::encode(&child.file_name()) else {
            continue;
        };
        if file_name.starts_with('.') {
            continue;
        }
        let path = child.path();
        let file_type = child.file_type().map_err(failed)?;
        if file_type.is_dir() {
            collect(&path, &format!("{prefix}{file_name}/"), names)?;
        } else if let Some(stem) = file_name.strip_suffix(".gpg") {
            if !stem.is_empty() && is_regular_file(&path, file_type) {
                names.push(format!("{prefix}{stem}"));
            }
        }
    }
    Ok(())
}

fn is_regular_file(path: &Path, file_type: std::fs::FileType) -> bool {
    file_type.is_file()
        || (file_type.is_symlink() && std::fs::metadata(path).is_ok_and(|target| target.is_file()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_nested_entries_and_skips_hidden_paths() {
        let root = tempfile::tempdir().unwrap();
        let base = root.path();
        std::fs::create_dir_all(base.join("work/dev")).unwrap();
        std::fs::create_dir_all(base.join(".git/objects")).unwrap();
        std::fs::write(base.join(".gpg-id"), "key\n").unwrap();
        std::fs::write(base.join("bank.gpg"), "").unwrap();
        std::fs::write(base.join("work/github.gpg"), "").unwrap();
        std::fs::write(base.join("work/dev/ssh.gpg"), "").unwrap();
        std::fs::write(base.join("work/notes.txt"), "").unwrap();
        std::fs::write(base.join("work/.hidden.gpg"), "").unwrap();
        std::fs::write(base.join(".git/objects/stray.gpg"), "").unwrap();

        assert_eq!(
            entry_names(base).unwrap(),
            vec!["bank", "work/dev/ssh", "work/github"]
        );
    }

    #[cfg(unix)]
    #[test]
    fn lists_only_regular_files_and_links_to_them() {
        use std::os::unix::fs::symlink;

        let root = tempfile::tempdir().unwrap();
        let base = root.path();
        std::fs::create_dir_all(base.join("folder")).unwrap();
        std::fs::write(base.join("real.gpg"), "").unwrap();
        symlink(base.join("real.gpg"), base.join("alias.gpg")).unwrap();
        symlink(base.join("nowhere.gpg"), base.join("dangling.gpg")).unwrap();
        symlink(base.join("folder"), base.join("dir-link.gpg")).unwrap();
        let fifo = std::process::Command::new("mkfifo")
            .arg(base.join("pipe.gpg"))
            .status()
            .unwrap();
        assert!(fifo.success());

        assert_eq!(entry_names(base).unwrap(), vec!["alias", "real"]);
    }

    #[cfg(unix)]
    #[test]
    fn reports_a_folder_it_cannot_read() {
        use std::os::unix::fs::PermissionsExt;

        let root = tempfile::tempdir().unwrap();
        let locked = root.path().join("locked");
        std::fs::create_dir(&locked).unwrap();
        std::fs::write(locked.join("bank.gpg"), "").unwrap();
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();

        let result = entry_names(root.path());
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o700)).unwrap();
        let message = result.unwrap_err().to_string();
        assert!(message.contains(&locked.display().to_string()));
    }

    #[cfg(unix)]
    #[test]
    fn escapes_control_characters_in_the_folder_it_reports() {
        use std::os::unix::fs::PermissionsExt;

        let root = tempfile::tempdir().unwrap();
        let locked = root.path().join("lock\u{1b}[2J\ted");
        std::fs::create_dir(&locked).unwrap();
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();

        let result = entry_names(root.path());
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o700)).unwrap();
        let message = result.unwrap_err().to_string();
        assert!(message.contains("lock\\x1b[2J\\x09ed"));
        assert!(!message.chars().any(char::is_control));
    }

    #[cfg(unix)]
    #[test]
    fn lists_names_that_are_not_utf8_under_an_escaped_name() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join(OsStr::from_bytes(b"caf\xe9"));
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("bank.gpg"), "").unwrap();
        std::fs::write(root.path().join(OsStr::from_bytes(b"\xff.gpg")), "").unwrap();
        std::fs::write(root.path().join("back\\slash.gpg"), "").unwrap();

        let names = entry_names(root.path()).unwrap();
        assert_eq!(names, vec!["\\xff", "back\\\\slash", "caf\\xe9/bank"]);
        assert_eq!(name::decode(&names[2]), OsStr::from_bytes(b"caf\xe9/bank"));
    }
}
