use super::manage::*;
use super::with_state;
use crate::store::EntryKind;
use cursive::traits::{Nameable, Scrollable};
use cursive::views::{Dialog, EditView, LinearLayout, ListView, SelectView, TextView};
use cursive::Cursive;

#[derive(Clone, Copy)]
enum Add {
    Manual,
    Generated,
    Totp,
    File,
    Detected,
}
pub fn add(s: &mut Cursive) {
    if !with_state(s, |a| a.store.is_initialized()) {
        setup(s);
        return;
    }
    let detected = crate::clipboard::read_totp_uri();
    let mut menu = SelectView::new();
    menu.add_item("Password          Enter a password yourself", Add::Manual);
    menu.add_item("Generate password Create a random password", Add::Generated);
    menu.add_item("Authenticator     Save an otpauth:// TOTP URI", Add::Totp);
    menu.add_item("Encrypted file    Import a local file", Add::File);
    if detected.is_some() {
        menu.add_item(
            "Clipboard TOTP    Import detected authenticator URI",
            Add::Detected,
        );
    }
    layer(
        s,
        Dialog::around(
            menu.on_submit(move |s, kind| {
                let kind = *kind;
                s.pop_layer();
                add_form(s, kind, detected.clone());
            })
            .scrollable(),
        )
        .title(" Add entry ")
        .button("Cancel", |s| {
            s.pop_layer();
        }),
    );
}
fn add_form(s: &mut Cursive, kind: Add, detected: Option<String>) {
    let prefix = with_state(s, |a| {
        if a.folders && !a.folder.is_empty() {
            format!("{}/", a.folder)
        } else {
            String::new()
        }
    });
    let suggestion = if matches!(kind, Add::Detected) {
        detected
            .as_deref()
            .and_then(|uri| uri.strip_prefix("otpauth://totp/"))
            .and_then(|rest| rest.split('?').next())
            .map(|label| label.replace(['/', '\\'], "-"))
            .unwrap_or_default()
    } else {
        String::new()
    };
    let mut form = ListView::new().child(
        "Name / path",
        EditView::new()
            .content(format!("{prefix}{suggestion}"))
            .with_name("new-name"),
    );
    let (title, explanation) = match kind {
        Add::Manual => {
            form.add_child("Password", EditView::new().secret().with_name("new-data"));
            (
                "Add password",
                "Choose a unique name. The password stays masked.",
            )
        }
        Add::Generated => {
            form.add_child(
                "Length",
                EditView::new().content("24").with_name("new-data"),
            );
            (
                "Generate password",
                "Generate a random password and encrypt it immediately.",
            )
        }
        Add::Totp | Add::Detected => {
            form.add_child(
                "TOTP URI",
                EditView::new()
                    .secret()
                    .content(detected.unwrap_or_default())
                    .with_name("new-data"),
            );
            (
                "Add authenticator",
                "Paste an otpauth://totp/ URI. The secret stays masked.",
            )
        }
        Add::File => {
            form.add_child("Source file", EditView::new().with_name("new-data"));
            (
                "Import file",
                "Encrypt a local file. The original file remains in place.",
            )
        }
    };
    layer(
        s,
        Dialog::around(
            LinearLayout::vertical()
                .child(TextView::new(explanation))
                .child(form),
        )
        .title(title)
        .button("Add entry", move |s| {
            let name = value(s, "new-name");
            let data = value(s, "new-data");
            let prepared: Result<(Vec<u8>, EntryKind), String> = match kind {
                Add::Manual => {
                    if data.is_empty() {
                        Err("Enter a password.".into())
                    } else {
                        Ok((data.into_bytes(), EntryKind::Password))
                    }
                }
                Add::Generated => data
                    .parse::<usize>()
                    .map_err(|_| "Enter a numeric length.".into())
                    .and_then(crate::secrets::generate)
                    .map(|p| (p.into_bytes(), EntryKind::Password)),
                Add::Totp | Add::Detected => {
                    crate::secrets::totp(&data).map(|_| (data.into_bytes(), EntryKind::Totp))
                }
                Add::File => std::fs::read(&data)
                    .map(|bytes| (bytes, EntryKind::File))
                    .map_err(|e| format!("Could not read source file: {e}")),
            };
            let result = prepared
                .and_then(|(bytes, kind)| with_state(s, |a| a.store.insert(&name, &bytes, kind)));
            finish(
                s,
                result,
                "Entry encrypted and saved. Enter copies it from the picker.",
            );
        })
        .button("Cancel", |s| {
            s.pop_layer();
        }),
    );
}
