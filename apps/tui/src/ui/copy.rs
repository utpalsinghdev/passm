use cursive::Cursive;

use super::state::Outcome;
use super::{dialog, with_state};
use crate::history::unix_now;
use crate::store::printable_path;

const ERROR_TITLE: &str = "Could not copy the password";

pub fn copy_entry(siv: &mut Cursive, name: &str) {
    let password = with_state(siv, |state| state.store.decrypt_password(name));
    let password = match password {
        Ok(password) => password,
        Err(error) => return dialog::show(siv, ERROR_TITLE, error.to_string()),
    };
    if let Err(message) = crate::clipboard::copy(&password) {
        return dialog::show(siv, ERROR_TITLE, message);
    }
    drop(password);
    with_state(siv, |state| {
        let history_error = state
            .history
            .record_pick(name, unix_now())
            .err()
            .map(|error| format!("{}: {error}", printable_path(state.history.path())));
        state.outcome = Outcome::Copied {
            name: name.to_string(),
            history_error,
        };
    });
    siv.quit();
}
