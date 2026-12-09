use super::manage::*;
use super::recovery::history;
use super::state::ExternalTask;
use super::with_state;
use crate::store::EntryKind;
use cursive::traits::Scrollable;
use cursive::views::{Dialog, SelectView};
use cursive::Cursive;

#[derive(Clone, Copy)]
enum Action {
    Copy,
    Edit,
    Rename,
    Move,
    Export,
    Rotate,
    History,
}
pub fn actions(s: &mut Cursive, name: &str) {
    let kind = with_state(s, |a| a.kind(name));
    let mut menu = SelectView::new();
    if !matches!(kind, EntryKind::File) {
        menu.add_item("Copy      Copy to clipboard and exit", Action::Copy);
        menu.add_item("Edit      Open decrypted text in your editor", Action::Edit);
    }
    menu.add_item("Rename    Change the name in this folder", Action::Rename);
    menu.add_item("Move      Choose another folder", Action::Move);
    menu.add_item(
        "Export    Write a decrypted copy to a local path",
        Action::Export,
    );
    if matches!(kind, EntryKind::Password) {
        menu.add_item(
            "Rotate    Replace the stored password; keep notes",
            Action::Rotate,
        );
    }
    menu.add_item(
        "History   Review Git revisions and restore",
        Action::History,
    );
    let name = name.to_string();
    let title = format!(" Actions · {name} ");
    layer(
        s,
        Dialog::around(
            menu.on_submit(move |s, action| {
                let action = *action;
                s.pop_layer();
                act(s, &name, action);
            })
            .scrollable(),
        )
        .title(title)
        .button("Cancel", |s| {
            s.pop_layer();
        }),
    );
}
fn act(s: &mut Cursive, name: &str, action: Action) {
    let entry = name.to_string();
    match action {
        Action::Copy => super::copy::copy_entry(s, name),
        Action::Edit => layer(
            s,
            Dialog::text("Nano opens by default unless you set PASSM_EDITOR, VISUAL or EDITOR.\n\nNano: type normally. Ctrl+O, then Enter saves; Ctrl+X returns. To discard unsaved changes, press Ctrl+X, then N.\n\nVim/Neovim: i starts typing. Esc, :wq, Enter saves and exits; Esc, :q!, Enter discards.\n\nOnly saved changes are encrypted back into your store.")
                .title("Edit entry")
                .button("Open editor", move |s| {
                    s.pop_layer();
                    external(s, ExternalTask::Edit(entry.clone()));
                })
                .button("Cancel", |s| {
                    s.pop_layer();
                }),
        ),
        Action::Export => export(s, name),
        Action::History => history(s, name),
        Action::Rename => prompt(s, "Rename entry", "New name in the same folder:", name.rsplit('/').next().unwrap_or(name), move |s, leaf| {
            if leaf.is_empty() || leaf.contains('/') { error(s, "Enter a name without '/'. Use Move to change folders.".into()); return; }
            let target = entry.rsplit_once('/').map(|(folder, _)| format!("{folder}/{leaf}")).unwrap_or(leaf);
            let result = with_state(s, |a| a.store.rename(&entry, &target)); finish(s, result, "Entry renamed.");
        }),
        Action::Move => prompt(s, "Move entry", "Destination folder; empty means the top level:", name.rsplit_once('/').map(|(p, _)| p).unwrap_or(""), move |s, folder| {
            let leaf = entry.rsplit('/').next().unwrap_or(&entry);
            let folder = folder.trim_matches('/');
            let target = if folder.is_empty() { leaf.into() } else { format!("{folder}/{leaf}") };
            let result = with_state(s, |a| a.store.rename(&entry, &target)); finish(s, result, "Entry moved.");
        }),
        Action::Rotate => confirm(s, "Rotate password?", format!("Replace the stored password for {name}?\n\nThis changes your store only. You must set the new password on the website yourself. Other lines stay intact. Git history can recover earlier committed values."), move |s| {
            let result = with_state(s, |a| {
                let bytes = a.store.read(&entry)?;
                let old = String::from_utf8(bytes).map_err(|_| "Password entry is not UTF-8.".to_string())?;
                let password = crate::secrets::generate(24)?;
                let notes = old.split_once('\n').map(|(_, tail)| format!("\n{tail}")).unwrap_or_default();
                a.store.replace(&entry, format!("{password}{notes}").as_bytes())
            });
            finish(s, result, "New password saved. Copy it from the picker, then update the website. Use History to recover committed revisions.");
        }),
    }
}
