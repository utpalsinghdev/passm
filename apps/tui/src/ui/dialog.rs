use cursive::event::Key;
use cursive::views::{Dialog, OnEventView};
use cursive::Cursive;

pub fn error(siv: &mut Cursive, title: &str, message: String) {
    let dialog = Dialog::text(message)
        .title(title)
        .button("Back to the list", |siv| {
            siv.pop_layer();
        });
    let dialog = OnEventView::new(dialog).on_event(Key::Esc, |siv| {
        siv.pop_layer();
    });
    siv.add_layer(dialog);
}
