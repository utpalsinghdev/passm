use super::state::ExternalTask;
use super::{dialog, picker, with_state};
use cursive::event::Key;
use cursive::traits::{Nameable, Resizable, Scrollable};
use cursive::views::{Dialog, EditView, LinearLayout, OnEventView, TextView};
use cursive::Cursive;

pub(super) fn layer(s: &mut Cursive, dialog: Dialog) {
    s.add_layer(OnEventView::new(dialog).on_event(Key::Esc, |s| {
        s.pop_layer();
    }));
}
pub(super) fn error(s: &mut Cursive, e: String) {
    dialog::show(s, "Could not complete action", e);
}
pub(super) fn finish(s: &mut Cursive, result: Result<(), String>, message: &str) {
    match result {
        Ok(()) => {
            s.pop_layer();
            picker::reload(s);
            dialog::show(s, "Saved", message.into());
        }
        Err(e) => error(s, e),
    }
}
pub(super) fn value(s: &mut Cursive, name: &str) -> String {
    s.call_on_name(name, |v: &mut EditView| v.get_content().to_string())
        .unwrap_or_default()
}
pub(super) fn prompt(
    s: &mut Cursive,
    title: &str,
    explanation: &str,
    initial: &str,
    action: impl Fn(&mut Cursive, String) + Send + Sync + 'static,
) {
    layer(
        s,
        Dialog::around(
            LinearLayout::vertical()
                .child(TextView::new(explanation))
                .child(
                    EditView::new()
                        .content(initial)
                        .with_name("input")
                        .min_width(24),
                ),
        )
        .title(title)
        .button("Save", move |s| {
            let input = value(s, "input");
            action(s, input);
        })
        .button("Cancel", |s| {
            s.pop_layer();
        }),
    );
}
pub(super) fn confirm(
    s: &mut Cursive,
    title: &str,
    message: String,
    action: impl Fn(&mut Cursive) + Send + Sync + 'static,
) {
    layer(
        s,
        Dialog::around(TextView::new(message).scrollable())
            .title(title)
            .button("Confirm", action)
            .button("Cancel", |s| {
                s.pop_layer();
            }),
    );
}
pub fn external(s: &mut Cursive, task: ExternalTask) {
    with_state(s, |a| a.pending = Some(task));
    s.quit();
}

pub use super::actions::actions;
pub use super::add::add;
pub use super::recovery::export;
pub use super::setup::setup;
pub(super) fn safe(text: &str) -> String {
    text.chars()
        .flat_map(|c| {
            if c.is_control() {
                c.escape_default().collect::<Vec<_>>()
            } else {
                vec![c]
            }
        })
        .collect()
}
