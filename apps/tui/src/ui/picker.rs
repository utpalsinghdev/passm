use cursive::event::{Event, EventResult, Key};
use cursive::theme::Effect;
use cursive::traits::{Nameable, Resizable};
use cursive::utils::markup::StyledString;
use cursive::view::View;
use cursive::views::{DummyView, EditView, LinearLayout, OnEventView, SelectView, TextView};
use cursive::Cursive;

use super::entry_list::EntryList;
use super::header::Header;
use super::hints::Hints;
use super::selected::SelectedName;
use super::shorten::first_difference;
use super::state::PickerState;
use super::{copy, dialog, with_state};
use crate::history::unix_now;
use crate::search::rank;
use crate::store::printable_path;

const HEADER: &str = "picker-header";
const QUERY: &str = "picker-query";
const LIST: &str = "picker-list";
const SCROLL: &str = "picker-scroll";
const SELECTED: &str = "picker-selected";
const MESSAGE: &str = "picker-message";
const HINTS: &[&str] = &[
    "Enter copy",
    "Esc quit",
    "↑/↓ move",
    "Ctrl+S sort",
    "Ctrl+O full name",
];
const FULL_NAME_TITLE: &str = "Full name";

pub fn show(siv: &mut Cursive) {
    let store_path = with_state(siv, |state| printable_path(state.store.root()));
    let query = LinearLayout::horizontal()
        .child(TextView::new(StyledString::styled("Search ", Effect::Bold)))
        .child(
            EditView::new()
                .on_edit(|siv, _, _| refresh(siv))
                .on_submit(|siv, _| copy_selected(siv))
                .with_name(QUERY)
                .full_width(),
        );
    let list = SelectView::<String>::new()
        .on_select(|siv, name: &String| show_selected(siv, Some(name)))
        .on_submit(|siv, name: &String| copy::copy_entry(siv, name))
        .with_name(LIST);
    let layout = LinearLayout::vertical()
        .child(Header::new(store_path).with_name(HEADER))
        .child(query)
        .child(DummyView)
        .child(TextView::new("").with_name(MESSAGE))
        .child(EntryList::new(list).with_name(SCROLL).full_height())
        .child(SelectedName::new().with_name(SELECTED))
        .child(Hints::new(HINTS));

    let mut view = OnEventView::new(layout);
    for key in [Key::Up, Key::Down, Key::PageUp, Key::PageDown] {
        view.set_on_pre_event(Event::Key(key), move |siv| move_selection(siv, key));
    }
    view.set_on_pre_event(Event::CtrlChar('s'), |siv| {
        with_state(siv, |state| state.sort = state.sort.toggled());
        refresh(siv);
    });
    view.set_on_pre_event(Event::CtrlChar('o'), show_full_name);
    view.set_on_pre_event(Event::Key(Key::Esc), |siv| siv.quit());
    siv.add_fullscreen_layer(view.full_screen());
    siv.focus_name(QUERY).ok();
    refresh(siv);
}

fn refresh(siv: &mut Cursive) {
    let Some(query) = siv.call_on_name(QUERY, |field: &mut EditView| field.get_content()) else {
        return;
    };
    let (rows, status, message) = with_state(siv, |state| {
        let order = rank(
            &state.names,
            &query,
            state.sort,
            state.history.records(),
            unix_now(),
        );
        let rows: Vec<(String, String)> = order
            .iter()
            .map(|index| (state.names[*index].clone(), state.names[*index].clone()))
            .collect();
        let status = format!(
            "{} of {}  Sort: {}",
            rows.len(),
            state.names.len(),
            state.sort.label()
        );
        let message = empty_message(state, &query, rows.is_empty());
        (rows, status, message)
    });
    let first = rows.first().map(|(_, name)| name.clone());
    siv.call_on_name(HEADER, |header: &mut Header| header.set_status(status));
    siv.call_on_name(MESSAGE, |view: &mut TextView| view.set_content(message));
    siv.call_on_name(LIST, |list: &mut SelectView<String>| {
        list.clear();
        list.add_all(rows);
        list.set_selection(0);
    });
    siv.call_on_name(SCROLL, |scroll: &mut EntryList| scroll.scroll_to_top());
    show_selected(siv, first.as_ref());
}

fn show_selected(siv: &mut Cursive, name: Option<&String>) {
    let name = name.cloned();
    let focus = name.as_deref().and_then(|name| {
        siv.call_on_name(LIST, |list: &mut SelectView<String>| {
            let shown: Vec<&str> = list.iter().map(|(_, other)| other.as_str()).collect();
            first_difference(name, &shown)
        })
        .flatten()
    });
    siv.call_on_name(SELECTED, |view: &mut SelectedName| view.set(name, focus));
}

fn show_full_name(siv: &mut Cursive) {
    if let Some(name) = selected_name(siv) {
        dialog::show(siv, FULL_NAME_TITLE, name.to_string());
    }
}

fn empty_message(state: &PickerState, query: &str, nothing_shown: bool) -> String {
    if state.names.is_empty() {
        "This password store is empty. Add an entry with `pass insert <name>`, then start passm again.".to_string()
    } else if nothing_shown {
        format!("No entries match \"{query}\".")
    } else {
        String::new()
    }
}

fn copy_selected(siv: &mut Cursive) {
    if let Some(name) = selected_name(siv) {
        copy::copy_entry(siv, &name);
    }
}

fn selected_name(siv: &mut Cursive) -> Option<std::sync::Arc<String>> {
    siv.call_on_name(LIST, |list: &mut SelectView<String>| list.selection())
        .flatten()
}

fn move_selection(siv: &mut Cursive, key: Key) {
    let result = siv.call_on_name(SCROLL, |scroll: &mut EntryList| {
        scroll.on_event(Event::Key(key))
    });
    if let Some(EventResult::Consumed(Some(callback))) = result {
        callback(siv);
    }
}
