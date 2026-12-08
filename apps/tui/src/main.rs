mod clipboard;
mod history;
mod search;
mod store;
mod ui;

use std::process::ExitCode;

use history::History;
use store::Store;

fn main() -> ExitCode {
    if clipboard::is_holder_process() {
        return clipboard::hold_from_stdin();
    }
    let store = match Store::discover(std::env::var_os("PASSWORD_STORE_DIR"), dirs::home_dir()) {
        Ok(store) => store,
        Err(error) => {
            eprintln!("passm: {error}");
            return ExitCode::FAILURE;
        }
    };
    let Some(history_path) = History::default_path() else {
        eprintln!("passm: could not find your user data directory to keep usage history.");
        return ExitCode::FAILURE;
    };
    ui::run(store, History::load(history_path))
}
