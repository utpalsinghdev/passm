mod clipboard;
mod editor;
mod history;
mod search;
mod secrets;
mod store;
mod ui;
mod update;

use std::process::ExitCode;

use history::History;
use store::Store;

fn main() -> ExitCode {
    if clipboard::is_holder_process() {
        return clipboard::hold_from_stdin();
    }
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if !args.is_empty() {
        if args.len() == 1 {
            if args[0] == "--check-update" {
                return update::run(true);
            }
            if args[0] == "--update" {
                return update::run(false);
            }
            if args[0] == "--help" || args[0] == "-h" {
                println!("Usage: passm [--check-update | --update | --help]\n\n--check-update  Check the latest stable GitHub release\n--update        Install a newer stable release and exit\n\nIn the picker: Ctrl+U updates, F1 opens keyboard help.");
                return ExitCode::SUCCESS;
            }
        }
        eprintln!("passm: unknown arguments; see --help.");
        return ExitCode::FAILURE;
    }
    #[cfg(unix)]
    configure_gpg_terminal();
    let root = std::env::var_os("PASSWORD_STORE_DIR")
        .filter(|value| !value.is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| dirs::home_dir().map(|home| home.join(".password-store")));
    let Some(root) = root else {
        eprintln!("passm: could not find a home directory for the password store.");
        return ExitCode::FAILURE;
    };
    let store = Store::at(root);
    let Some(history_path) = History::default_path() else {
        eprintln!("passm: could not find your user data directory to keep usage history.");
        return ExitCode::FAILURE;
    };
    ui::run(store, History::load(history_path))
}

#[cfg(unix)]
fn configure_gpg_terminal() {
    use std::io::IsTerminal;
    use std::process::{Command, Stdio};

    if !std::io::stdin().is_terminal() {
        return;
    }
    let Ok(output) = Command::new("tty").stdin(Stdio::inherit()).output() else {
        return;
    };
    if output.status.success() {
        if let Ok(terminal) = String::from_utf8(output.stdout) {
            std::env::set_var("GPG_TTY", terminal.trim());
        }
    }
}
