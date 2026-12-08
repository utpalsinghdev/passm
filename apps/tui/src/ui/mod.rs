mod copy;
mod dialog;
mod entry_list;
mod header;
mod hints;
mod labels;
mod picker;
mod selected;
mod shorten;
mod state;

use std::process::ExitCode;

use cursive::theme::Theme;
use cursive::Cursive;

use crate::history::History;
use crate::store::Store;
use state::{Outcome, PickerState};

pub fn run(store: Store, history: History) -> ExitCode {
    let names = match store.entry_names() {
        Ok(names) => names,
        Err(error) => {
            eprintln!("passm: {error}");
            return ExitCode::FAILURE;
        }
    };
    let mut siv = cursive::default();
    siv.set_theme(Theme::terminal_default());
    siv.set_user_data(PickerState::new(store, history, names));
    picker::show(&mut siv);
    siv.run();
    let outcome = siv
        .take_user_data::<PickerState>()
        .map(|state| state.outcome)
        .unwrap_or(Outcome::Quit);
    drop(siv);
    report(outcome)
}

fn report(outcome: Outcome) -> ExitCode {
    if let Outcome::Copied {
        name,
        history_error,
    } = outcome
    {
        println!("Copied the password for {name} to the clipboard.");
        if let Some(error) = history_error {
            eprintln!("passm: could not save usage history: {error}");
        }
    }
    ExitCode::SUCCESS
}

fn with_state<R>(siv: &mut Cursive, action: impl FnOnce(&mut PickerState) -> R) -> R {
    siv.with_user_data(action)
        .expect("picker state is installed before the UI starts")
}
