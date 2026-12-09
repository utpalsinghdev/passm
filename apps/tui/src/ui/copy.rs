use super::state::Outcome;
use super::{dialog, with_state};
use crate::history::unix_now;
use crate::store::{printable_path, EntryKind};
use cursive::Cursive;

pub fn copy_entry(siv: &mut Cursive, name: &str) {
    if with_state(siv, |a| matches!(a.store.kind(name), EntryKind::File)) {
        super::manage::export(siv, name);
        return;
    }
    let password = with_state(siv, |a| {
        if matches!(a.store.kind(name), EntryKind::Password) {
            return a.store.decrypt_password(name).map_err(|e| e.to_string());
        }
        let bytes = a.store.read(name)?;
        let contents =
            String::from_utf8(bytes).map_err(|_| "Entry is not UTF-8 text".to_string())?;
        crate::secrets::totp(&contents)
    });
    let password = match password {
        Ok(p) => p,
        Err(e) => return dialog::show(siv, "Could not copy", e),
    };
    if let Err(e) = crate::clipboard::copy(&password) {
        return dialog::show(siv, "Could not copy", e);
    }
    drop(password);
    with_state(siv, |a| {
        let history_error = a
            .history
            .record_pick(name, unix_now())
            .err()
            .map(|e| format!("{}: {e}", printable_path(a.history.path())));
        a.outcome = Outcome::Copied {
            name: name.into(),
            history_error,
        };
    });
    siv.quit();
}
