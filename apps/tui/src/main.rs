mod clipboard;
mod search;
mod secrets;
mod store;

use std::process::ExitCode;

fn main() -> ExitCode {
    if std::env::args().nth(1).as_deref() == Some(clipboard::HOLD_FLAG) {
        return clipboard::hold_from_stdin();
    }
    let store = store::Store::open(store::Store::default_location());
    println!("{} entries", store.entries().len());
    ExitCode::SUCCESS
}
