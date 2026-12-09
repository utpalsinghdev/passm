use std::io::Write;
use std::path::Path;
use std::process::Command;

use crate::store::Store;

pub fn edit_entry(store: &mut Store, name: &str) -> Result<(), String> {
    let original = store.read(name)?;
    let workspace = if cfg!(target_os = "linux") && Path::new("/dev/shm").is_dir() {
        tempfile::Builder::new()
            .prefix("passm-")
            .tempdir_in("/dev/shm")
    } else {
        tempfile::Builder::new().prefix("passm-").tempdir()
    }
    .map_err(|_| "Could not create a private editor folder.".to_string())?;
    let path = workspace.path().join("entry.txt");
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options
        .open(&path)
        .and_then(|mut file| file.write_all(&original))
        .map_err(|_| "Could not prepare the private editor file.".to_string())?;
    let editor = ["PASSM_EDITOR", "VISUAL", "EDITOR"]
        .iter()
        .find_map(|key| {
            std::env::var(key)
                .ok()
                .filter(|value| !value.trim().is_empty())
        })
        .unwrap_or_else(|| "nano".into());
    let basename = Path::new(&editor)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");
    if !matches!(basename, "nano" | "vim" | "nvim" | "vi") {
        return Err("Set PASSM_EDITOR to the path of nano, vim or nvim, without arguments.".into());
    }
    let mut command = Command::new(&editor);
    if basename == "nano" {
        command.args([
            "--ignorercfiles",
            "--restricted",
            "--nonewlines",
            "--noconvert",
        ]);
    } else {
        command.args(["-u", "NONE", "-n", "-i", "NONE", "--noplugin"]);
        if basename != "nvim" {
            command.args(["-U", "NONE", "-N"]);
        }
        command.args([
            "-c",
            "set nomodeline nobackup nowritebackup noundofile noshelltemp",
        ]);
        if basename == "nvim" {
            command.args(["-c", "set shada="]);
        } else {
            command.args(["-c", "set viminfo="]);
        }
    }
    let status = command
        .arg("--")
        .arg(&path)
        .current_dir(workspace.path())
        .env_remove("VIMINIT")
        .env_remove("EXINIT")
        .env_remove("GVIMINIT")
        .status()
        .map_err(|_| "Could not start the editor.".to_string())?;
    if !status.success() {
        return Err("Editor exited unsuccessfully; nothing was saved.".into());
    }
    let metadata = std::fs::symlink_metadata(&path)
        .map_err(|_| "Could not inspect the edited file.".to_string())?;
    if !metadata.is_file() {
        return Err("Editor draft must remain a regular file.".into());
    }
    let edited = std::fs::read(path).map_err(|_| "Could not read the edited file.".to_string())?;
    if edited != original {
        store.replace(name, &edited)?;
    }
    Ok(())
}

pub fn open_lazygit(root: &Path) -> Result<(), String> {
    let status = Command::new("lazygit")
        .arg("--path")
        .arg(root)
        .status()
        .map_err(|_| "Could not start lazygit; install it and try again.".to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err("Lazygit exited unsuccessfully.".into())
    }
}
