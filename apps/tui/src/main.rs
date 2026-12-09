mod clipboard;
mod editor;
mod history;
mod search;
mod secrets;
mod store;
mod ui;

use std::process::ExitCode;

use history::History;
use store::Store;

fn main() -> ExitCode {
    if clipboard::is_holder_process() {
        return clipboard::hold_from_stdin();
    }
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
