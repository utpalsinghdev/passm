use super::entry_list::EntryList;
use super::{copy, dialog, manage, with_state};
use crate::history::unix_now;
use crate::search::rank;
use crate::store::EntryKind;
use cursive::event::{Event, EventResult, Key};
use cursive::traits::{Nameable, Resizable};
use cursive::view::View;
use cursive::views::{EditView, LinearLayout, OnEventView, Panel, SelectView, TextView};
use cursive::Cursive;

pub fn show(siv: &mut Cursive) {
    let root = with_state(siv, |a| crate::store::printable_path(a.store.root()));
    let query = EditView::new()
        .content(with_state(siv, |state| state.query.clone()))
        .on_edit(|s, _, _| refresh(s))
        .on_submit(|s, _| activate(s))
        .with_name("query");
    let list = SelectView::<String>::new()
        .on_select(|s, name: &String| context(s, Some(name)))
        .on_submit(|s, _: &String| activate(s))
        .with_name("list");
    let left = LinearLayout::vertical()
        .child(Panel::new(query).title(" Search · type to filter "))
        .child(TextView::new("").with_name("status"))
        .child(
            Panel::new(EntryList::new(list).with_name("scroll"))
                .title(" Entries ")
                .full_height(),
        )
        .child(
            super::selected::SelectedName::new()
                .with_name("selected")
                .max_height(3),
        );
    let body = LinearLayout::vertical()
        .child(super::header::Header::new(root).with_name("header"))
        .child(super::responsive::Responsive::new(left).full_height())
        .child(super::hints::Hints::new(&[]).with_name("hints"));
    let mut view = OnEventView::new(body);
    for key in [Key::Up, Key::Down, Key::PageUp, Key::PageDown] {
        view.set_on_pre_event(Event::Key(key), move |s| {
            let result = s.call_on_name("scroll", |v: &mut EntryList| v.on_event(Event::Key(key)));
            if let Some(EventResult::Consumed(Some(cb))) = result {
                cb(s);
            }
        });
    }
    view.set_on_pre_event(Event::CtrlChar('t'), |s| {
        with_state(s, |a| {
            a.folders = !a.folders;
            a.folder.clear();
        });
        clear_query(s);
    });
    view.set_on_pre_event(Event::CtrlChar('s'), |s| {
        with_state(s, |a| a.sort = a.sort.toggled());
        refresh(s);
    });
    view.set_on_pre_event(Event::CtrlChar('a'), manage::add);
    view.set_on_pre_event(Event::CtrlChar('e'), |s| {
        if let Some(n) = selected(s).filter(|n| !n.ends_with('/')) {
            manage::actions(s, &n);
        }
    });
    view.set_on_pre_event(Event::CtrlChar('g'), |s| {
        manage::external(s, super::state::ExternalTask::Git)
    });
    view.set_on_pre_event(Event::CtrlChar('u'), |s| {
        manage::external(s, super::state::ExternalTask::Update)
    });
    view.set_on_pre_event(Event::CtrlChar('o'), |s| {
        if let Some(n) = selected(s) {
            dialog::show(s, "Full name", n);
        }
    });
    view.set_on_pre_event(Event::Key(Key::F1), |s| dialog::show(s, "Keyboard guide", "Type to search ranked entry names. Enter copies the selected password or current TOTP and exits. File entries open an export form.\n\n↑/↓ or PgUp/PgDn move · Ctrl+S smart/A–Z\nCtrl+T switch flat search / folders\nEnter opens a folder · Esc returns to its parent\nCtrl+A add in the current folder\nCtrl+E entry actions · Ctrl+G LazyGit\nCtrl+U update passm and exit (restart afterward)\nCtrl+O full name · Tab change focus\nEsc clears search, goes back, then quits.\n\nContext shows names and types only. Secrets are decrypted only when you request an action.".into()));
    view.set_on_pre_event(Event::Key(Key::Esc), back);
    siv.add_fullscreen_layer(view.full_screen());
    siv.focus_name("query").ok();
    refresh(siv);
}

pub fn reload(s: &mut Cursive) {
    match with_state(s, |a| a.store.entry_names()) {
        Ok(names) => {
            with_state(s, |state| {
                state.kinds = names
                    .iter()
                    .map(|name| (name.clone(), state.store.kind(name)))
                    .collect();
                state.names = names;
            });
            refresh(s);
        }
        Err(e) => dialog::show(s, "Could not read store", e.to_string()),
    }
}
fn clear_query(s: &mut Cursive) {
    s.call_on_name("query", |v: &mut EditView| v.set_content(""));
    refresh(s);
}
fn back(s: &mut Cursive) {
    let query = s
        .call_on_name("query", |v: &mut EditView| v.get_content())
        .unwrap();
    if !query.is_empty() {
        clear_query(s);
        return;
    }
    let went_back = with_state(s, |a| {
        if a.folders && !a.folder.is_empty() {
            a.folder = a
                .folder
                .rsplit_once('/')
                .map(|(p, _)| p.to_string())
                .unwrap_or_default();
            true
        } else {
            false
        }
    });
    if went_back {
        refresh(s);
    } else {
        s.quit();
    }
}
pub fn refresh(s: &mut Cursive) {
    let query = s
        .call_on_name("query", |v: &mut EditView| v.get_content())
        .unwrap_or_default();
    let (rows, status, hints) = with_state(s, |a| {
        a.query = query.to_string();
        let mut names = a.names.clone();
        if a.folders {
            let prefix = if a.folder.is_empty() {
                String::new()
            } else {
                format!("{}/", a.folder)
            };
            names = names
                .into_iter()
                .filter_map(|name| {
                    let rest = name.strip_prefix(&prefix)?;
                    Some(if let Some((folder, _)) = rest.split_once('/') {
                        format!("{prefix}{folder}/")
                    } else {
                        name
                    })
                })
                .collect();
            names.sort();
            names.dedup();
        }
        let rows: Vec<String> = rank(&names, &query, a.sort, a.history.records(), unix_now())
            .into_iter()
            .map(|i| names[i].clone())
            .collect();
        let mode = if a.folders {
            format!("Folders /{}", a.folder)
        } else {
            "All entries".into()
        };
        let empty = if rows.is_empty() {
            " · No matches — Ctrl+A to add, Esc to clear"
        } else {
            ""
        };
        let status = format!(
            " {mode} · {} results · {}{empty}",
            rows.len(),
            a.sort.label()
        );
        (
            rows,
            status,
            if a.folders {
                &[
                    "Enter open/copy",
                    "Esc back",
                    "Ctrl+A add here",
                    "Ctrl+T all entries",
                    "Ctrl+E actions",
                    "Ctrl+G Git",
                    "Ctrl+U update",
                    "F1 help",
                ][..]
            } else {
                &[
                    "Enter copy",
                    "Esc quit",
                    "↑/↓ move",
                    "Ctrl+A add",
                    "Ctrl+E actions",
                    "Ctrl+T folders",
                    "Ctrl+G Git",
                    "Ctrl+S sort",
                    "Ctrl+U update",
                    "F1 help",
                ][..]
            },
        )
    });
    let badges = with_state(s, |a| {
        rows.iter()
            .map(|name| {
                let badge = if name.ends_with('/') {
                    "[dir]"
                } else {
                    match a.kind(name) {
                        EntryKind::Password => "[pass]",
                        EntryKind::Totp => "[otp]",
                        EntryKind::File => "[file]",
                    }
                };
                (name.clone(), badge)
            })
            .collect()
    });
    s.call_on_name("scroll", |v: &mut EntryList| v.set_badges(badges));
    let first = rows.first().cloned();
    s.call_on_name("status", |v: &mut TextView| v.set_content(status));
    s.call_on_name("hints", |v: &mut super::hints::Hints| v.set(hints));
    s.call_on_name("header", |v: &mut super::header::Header| {
        v.set_status("GPG encrypted".into())
    });
    s.call_on_name("list", |v: &mut SelectView<String>| {
        v.clear();
        for name in rows {
            v.add_item(name.clone(), name);
        }
        v.set_selection(0);
    });
    s.call_on_name("scroll", |v: &mut EntryList| v.scroll_to_top());
    context(s, first.as_deref());
}
fn context(s: &mut Cursive, name: Option<&str>) {
    let primary = match name {
        Some(n) if n.ends_with('/') => "Enter open folder",
        Some(n) if with_state(s, |a| matches!(a.kind(n), EntryKind::File)) => "Enter export file",
        Some(n) if with_state(s, |a| matches!(a.kind(n), EntryKind::Totp)) => "Enter copy code",
        _ => "Enter copy",
    };
    s.call_on_name("hints", |v: &mut super::hints::Hints| {
        v.set_primary(primary)
    });

    let description = name.map(|n| {
        let kind = if n.ends_with('/') { "Folder" } else { with_state(s, |a| match a.kind(n) { EntryKind::Password => "Password", EntryKind::Totp => "Authenticator", EntryKind::File => "Encrypted file" }) };
        format!("{kind}\n\n{n}\n\n{}\n\nCtrl+A  Add entry\nCtrl+E  Entry actions\nCtrl+G  Git history\nF1      Keyboard guide", if n.ends_with('/') { "Enter to browse this folder." } else { "Enter to copy or export.\nSecrets stay hidden here." })
    }).unwrap_or_else(|| "No entry selected.\n\nType a different search or press Ctrl+A to add an entry.".into());
    s.call_on_name("context", |v: &mut TextView| v.set_content(description));
    s.call_on_name("selected", |v: &mut super::selected::SelectedName| {
        v.set(name.map(str::to_string))
    });
}
fn selected(s: &mut Cursive) -> Option<String> {
    s.call_on_name("list", |v: &mut SelectView<String>| v.selection())
        .flatten()
        .map(|n| (*n).clone())
}
fn activate(s: &mut Cursive) {
    if let Some(name) = selected(s) {
        if name.ends_with('/') {
            with_state(s, |a| a.folder = name.trim_end_matches('/').into());
            clear_query(s);
        } else {
            copy::copy_entry(s, &name);
        }
    }
}
