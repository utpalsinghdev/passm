use cursive::event::Key;
use cursive::theme::Effect;
use cursive::traits::Scrollable;
use cursive::utils::markup::StyledString;
use cursive::views::{Dialog, OnEventView, TextView};
use cursive::Cursive;

pub fn error(siv: &mut Cursive, title: &str, message: String) {
    let mut text = StyledString::styled(title, Effect::Bold);
    text.append_plain("\n\n");
    text.append_plain(message);
    let dialog =
        Dialog::around(TextView::new(text).scrollable()).button("Back to the list", |siv| {
            siv.pop_layer();
        });
    let dialog = OnEventView::new(dialog).on_event(Key::Esc, |siv| {
        siv.pop_layer();
    });
    siv.add_layer(dialog);
}
