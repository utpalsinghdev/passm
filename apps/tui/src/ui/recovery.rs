use super::manage::*;
use super::{dialog, picker, with_state};
use cursive::traits::{Resizable, Scrollable};
use cursive::views::{Dialog, LinearLayout, SelectView, TextView};
use cursive::Cursive;

pub fn export(s: &mut Cursive, name: &str) {
    let entry = name.to_string();
    prompt(
        s,
        "Export decrypted file",
        "Destination path. This writes unencrypted data and refuses to overwrite:",
        "",
        move |s, path| {
            let result = with_state(s, |a| a.store.read(&entry)).and_then(|bytes| {
                use std::io::Write;
                let mut options = std::fs::OpenOptions::new();
                options.write(true).create_new(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    options.mode(0o600);
                }
                let mut file = options
                    .open(&path)
                    .map_err(|e| format!("Could not create export: {e}"))?;
                file.write_all(&bytes)
                    .map_err(|e| format!("Could not write export: {e}"))
            });
            finish(s, result, "Decrypted copy exported to the requested path.");
        },
    );
}
pub(super) fn history(s: &mut Cursive, name: &str) {
    let revisions = match with_state(s, |a| a.store.revisions(name)) {
        Ok(r) => r,
        Err(e) => return error(s, e),
    };
    if revisions.is_empty() {
        dialog::show(
            s,
            "History",
            "No committed revisions for this entry. Ctrl+G opens LazyGit for repository recovery."
                .into(),
        );
        return;
    }
    let mut list = SelectView::<String>::new();
    for revision in revisions {
        list.add_item(
            format!("{}  {}", safe(&revision.commit), safe(&revision.summary)),
            revision.commit,
        );
    }
    let entry = name.to_string();
    layer(s, Dialog::around(LinearLayout::vertical().child(TextView::new("Choose a revision to restore. Contents stay hidden.\nRestoring replaces the current encrypted entry."))
        .child(list.on_submit(move |s, commit: &String| {
            let entry = entry.clone(); let commit = commit.clone();
            confirm(s, "Restore revision?", format!("Replace {entry} with revision {}?", safe(&commit)), move |s| {
                let result = with_state(s, |a| a.store.restore_revision(&entry, &commit));
                match result { Ok(()) => { s.pop_layer(); s.pop_layer(); picker::reload(s); dialog::show(s, "Restored", "Revision restored.".into()); }, Err(e) => error(s, e) }
            });
        }).scrollable().max_height(12))).title(" Git history ").button("Back", |s| { s.pop_layer(); }));
}
