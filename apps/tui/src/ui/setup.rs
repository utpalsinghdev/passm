use super::manage::*;
use super::state::ExternalTask;
use super::{picker, with_state};
use cursive::traits::{Nameable, Resizable, Scrollable};
use cursive::views::{Checkbox, Dialog, EditView, LinearLayout, ListView, SelectView, TextView};
use cursive::Cursive;

pub fn setup(s: &mut Cursive) {
    let (recipient, git) = with_state(s, |a| (a.setup.recipient.clone(), a.setup.git));
    let keys = crate::store::list_secret_keys();
    let mut listing_error = None;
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
            listing_error = Some(e);
        }
    }
    let selected = list.iter().position(|(_, id)| id == &recipient);
    if let Some(index) = selected {
        list.set_selection(index);
    }
    let mut git_checkbox = Checkbox::new();
    git_checkbox.set_checked(git);
    let form = LinearLayout::vertical()
        .child(TextView::new("Choose a GPG secret key to encrypt your store, or choose\nCreate GPG key to open GnuPG’s interactive wizard.\nGnuPG handles your identity and passphrase securely.\nYou will return here to initialize the store.\n"))
        .child(list.on_select(|s, id| { s.call_on_name("recipient", |v: &mut EditView| v.set_content(id)); }).with_name("keys").scrollable().max_height(6))
        .child(ListView::new().child("GPG recipient", EditView::new().content(recipient).with_name("recipient")))
        .child(LinearLayout::horizontal().child(git_checkbox.with_name("init-git")).child(TextView::new(" Keep Git history for recovery")));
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
                .button("Create GPG key", |s| {
                    let recipient = value(s, "recipient");
                    let git = s
                        .call_on_name("init-git", |v: &mut Checkbox| v.is_checked())
                        .unwrap_or(true);
                    with_state(s, |a| {
                        a.setup.recipient = recipient;
                        a.setup.git = git;
                    });
                    external(s, ExternalTask::CreateKey);
                })
                .button("Quit", |s| s.quit()),
        )
        .on_event(cursive::event::Key::Esc, |s| s.quit()),
    );
    if let Some(e) = listing_error {
        error(s, e);
    }
}
