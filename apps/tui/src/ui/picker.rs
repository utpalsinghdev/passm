use cursive::event::{Event, EventResult, Key};
use cursive::theme::{BaseColor, Color, Effect, Style};
use cursive::traits::{Nameable, Resizable, Scrollable};
use cursive::utils::markup::StyledString;
use cursive::view::View;
use cursive::views::{
    DummyView, EditView, LinearLayout, NamedView, OnEventView, ScrollView, SelectView, TextView,
};
use cursive::Cursive;

use super::state::PickerState;
use super::{copy, with_state};
use crate::history::unix_now;
use crate::search::rank;

const QUERY: &str = "picker-query";
const LIST: &str = "picker-list";
const SCROLL: &str = "picker-scroll";
const STATUS: &str = "picker-status";
const MESSAGE: &str = "picker-message";
const FOOTER: &str = "Enter copy password   ↑/↓ move   Ctrl+S sort   Esc quit";

type EntryScroll = ScrollView<NamedView<SelectView<String>>>;

pub fn show(siv: &mut Cursive) {
    let store_path = with_state(siv, |state| state.store.root().display().to_string());
    let mut title = StyledString::styled("passm  ", Effect::Bold);
    title.append_styled(store_path, dim());
    let header = LinearLayout::horizontal()
        .child(TextView::new(title).full_width())
        .child(TextView::new("").with_name(STATUS));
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
        .on_submit(|siv, name: &String| copy::copy_entry(siv, name))
        .with_name(LIST)
        .scrollable()
        .with_name(SCROLL)
        .full_height();
    let layout = LinearLayout::vertical()
        .child(header)
        .child(query)
        .child(DummyView)
        .child(TextView::new("").with_name(MESSAGE))
        .child(list)
        .child(TextView::new(StyledString::styled(FOOTER, dim())));

    let mut view = OnEventView::new(layout);
    for key in [Key::Up, Key::Down, Key::PageUp, Key::PageDown] {
        view.set_on_pre_event(Event::Key(key), move |siv| move_selection(siv, key));
    }
    view.set_on_pre_event(Event::CtrlChar('s'), |siv| {
        with_state(siv, |state| state.sort = state.sort.toggled());
        refresh(siv);
    });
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
            "{} of {}   Sort: {}",
            rows.len(),
            state.names.len(),
            state.sort.label()
        );
        let message = empty_message(state, &query, rows.is_empty());
        (rows, status, message)
    });
    siv.call_on_name(STATUS, |view: &mut TextView| view.set_content(status));
    siv.call_on_name(MESSAGE, |view: &mut TextView| view.set_content(message));
    siv.call_on_name(LIST, |list: &mut SelectView<String>| {
        list.clear();
        list.add_all(rows);
        list.set_selection(0);
    });
    siv.call_on_name(SCROLL, |scroll: &mut EntryScroll| scroll.scroll_to_top());
}

fn empty_message(state: &PickerState, query: &str, nothing_shown: bool) -> String {
    if state.names.is_empty() {
        "This password store is empty. Add an entry with `pass insert <name>`, then start passm again.".to_string()
    } else if nothing_shown {
        format!("No entries match \"{}\".", query.trim())
    } else {
        String::new()
    }
}

fn copy_selected(siv: &mut Cursive) {
    let selected = siv
        .call_on_name(LIST, |list: &mut SelectView<String>| list.selection())
        .flatten();
    if let Some(name) = selected {
        copy::copy_entry(siv, &name);
    }
}

fn move_selection(siv: &mut Cursive, key: Key) {
    let result = siv.call_on_name(SCROLL, |scroll: &mut EntryScroll| {
        scroll.on_event(Event::Key(key))
    });
    if let Some(EventResult::Consumed(Some(callback))) = result {
        callback(siv);
    }
}

fn dim() -> Style {
    Style::from(Color::Light(BaseColor::Black))
}
