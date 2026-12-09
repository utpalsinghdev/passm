mod actions;
mod add;
mod copy;
mod dialog;
mod entry_list;
mod header;
mod hints;
mod manage;
mod picker;
mod recovery;
mod responsive;
mod selected;
mod setup;
mod state;
mod text;

use crate::history::History;
use crate::store::Store;
use cursive::theme::{BaseColor, Color, ColorStyle, PaletteColor, PaletteStyle, Theme};
use cursive::Cursive;
use state::{ExternalTask, Outcome, PickerState};
use std::process::ExitCode;

pub fn run(store: Store, history: History) -> ExitCode {
    let mut state = PickerState::new(store, history, Vec::new());
    let mut external_error = None;
    loop {
        let mut siv = cursive::default();
        let mut theme = Theme::terminal_default();
        theme.palette[PaletteColor::Highlight] = Color::Dark(BaseColor::Cyan);
        theme.palette[PaletteColor::HighlightInactive] = Color::Dark(BaseColor::Cyan);
        theme.palette[PaletteColor::HighlightText] = Color::Dark(BaseColor::Black);
        theme.palette[PaletteColor::TitlePrimary] = Color::Light(BaseColor::Cyan);
        theme.palette[PaletteStyle::EditableText] = ColorStyle::new(
            Color::Light(BaseColor::White),
            Color::Dark(BaseColor::Black),
        )
        .into();
        theme.palette[PaletteStyle::EditableTextInactive] =
            ColorStyle::new(Color::Dark(BaseColor::White), Color::Dark(BaseColor::Black)).into();
        theme.palette[PaletteStyle::EditableTextCursor] =
            ColorStyle::new(Color::Dark(BaseColor::Black), Color::Light(BaseColor::Cyan)).into();
        siv.set_theme(theme);
        siv.set_user_data(state);
        picker::show(&mut siv);
        if !with_state(&mut siv, |state| state.store.is_initialized()) {
            manage::setup(&mut siv);
        } else {
            picker::reload(&mut siv);
        }
        if let Some((title, error)) = external_error.take() {
            dialog::show(&mut siv, title, error);
        }
        siv.run();
        state = siv
            .take_user_data::<PickerState>()
            .expect("UI state is installed");
        drop(siv);
        let result = match state.pending.take() {
            Some(ExternalTask::Copy(name)) => match copy::run(&mut state, &name) {
                Ok(outcome) => return report(outcome),
                Err(error) => {
                    external_error = Some(("Could not copy", error));
                    continue;
                }
            },
            Some(ExternalTask::Edit(name)) => crate::editor::edit_entry(&mut state.store, &name),
            Some(ExternalTask::Git) => crate::editor::open_lazygit(state.store.root()),
            Some(ExternalTask::Update) => return crate::update::run(false),
            Some(ExternalTask::CreateKey) => crate::store::create_secret_key().map(|fingerprint| {
                state.setup.recipient = fingerprint;
            }),
            None => return report(state.outcome),
        };
        external_error = result.err().map(|error| ("External tool failed", error));
    }
}

fn report(outcome: Outcome) -> ExitCode {
    if let Outcome::Copied {
        name,
        history_error,
    } = outcome
    {
        println!("Copied {name} to the clipboard.");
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
