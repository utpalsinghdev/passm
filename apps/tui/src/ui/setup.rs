use super::manage::*;
use super::{picker, with_state};
use cursive::traits::{Nameable, Resizable, Scrollable};
use cursive::views::{Checkbox, Dialog, EditView, LinearLayout, ListView, SelectView, TextView};
use cursive::Cursive;

pub fn setup(s: &mut Cursive) {
    let keys = crate::store::list_secret_keys();
    let mut list = SelectView::<String>::new();
    match keys {
        Ok(keys) => {
            for key in keys {
                list.add_item(
                    format!("{} · {}", safe(&key.user_id), safe(&key.fingerprint)),
                    key.fingerprint,
                );
            }
        }
        Err(e) => {
            error(s, e);
        }
    }
    let form = LinearLayout::vertical()
        .child(TextView::new("Choose an existing GPG secret key to encrypt your store.\nNo key will be created automatically.\n\nIf no keys appear, create one with gpg --full-generate-key,\nthen restart passm. Or enter a known recipient below.\n"))
        .child(list.on_select(|s, id| { s.call_on_name("recipient", |v: &mut EditView| v.set_content(id)); }).with_name("keys").scrollable().max_height(6))
        .child(ListView::new().child("GPG recipient", EditView::new().with_name("recipient")))
        .child(LinearLayout::horizontal().child(Checkbox::new().checked().with_name("init-git")).child(TextView::new(" Keep Git history for recovery")));
    s.add_layer(
        cursive::views::OnEventView::new(
            Dialog::around(form)
                .title(" Set up passm ")
                .button("Initialize store", |s| {
                    let mut id = value(s, "recipient");
                    if id.is_empty() {
                        id = s
                            .call_on_name("keys", |v: &mut SelectView<String>| v.selection())
                            .flatten()
                            .map(|v| (*v).clone())
                            .unwrap_or_default();
                    }
                    if id.trim().is_empty() {
                        error(
                            s,
                            "Select a GPG key or enter a recipient fingerprint.".into(),
                        );
                        return;
                    }
                    let git = s
                        .call_on_name("init-git", |v: &mut Checkbox| v.is_checked())
                        .unwrap_or(true);
                    let result = with_state(s, |a| a.store.initialize(id.trim(), git));
                    match result {
                        Ok(()) => {
                            s.pop_layer();
                            picker::reload(s);
                        }
                        Err(e) => {
                            if with_state(s, |state| state.store.is_initialized()) {
                                s.pop_layer();
                                picker::reload(s);
                            }
                            error(s, e);
                        }
                    }
                })
                .button("Quit", |s| s.quit()),
        )
        .on_event(cursive::event::Key::Esc, |s| s.quit()),
    );
}
