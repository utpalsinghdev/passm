use super::state::{ExternalTask, Outcome, PickerState};
use super::with_state;
use crate::history::unix_now;
use crate::store::{printable_path, EntryKind};
use cursive::Cursive;

pub fn copy_entry(siv: &mut Cursive, name: &str) {
    if with_state(siv, |state| matches!(state.kind(name), EntryKind::File)) {
        super::manage::export(siv, name);
        return;
    }
    super::manage::external(siv, ExternalTask::Copy(name.to_string()));
}

pub fn run(state: &mut PickerState, name: &str) -> Result<Outcome, String> {
    eprintln!("Copying {name}. Unlock GPG if prompted; Ctrl+C cancels.");
    let password = match state.store.kind(name) {
        EntryKind::Password => state
            .store
            .decrypt_password(name)
            .map_err(|e| e.to_string())?,
        EntryKind::Totp => {
            let bytes = state.store.read(name)?;
            let contents =
                String::from_utf8(bytes).map_err(|_| "Entry is not UTF-8 text".to_string())?;
            crate::secrets::totp(&contents)?
        }
        EntryKind::File => return Err("Use Export for encrypted file entries.".into()),
    };
    crate::clipboard::copy(&password)?;
    drop(password);
    let history_error = state
        .history
        .record_pick(name, unix_now())
        .err()
        .map(|error| format!("{}: {error}", printable_path(state.history.path())));
    Ok(Outcome::Copied {
        name: name.into(),
        history_error,
    })
}
