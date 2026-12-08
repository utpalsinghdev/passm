use crate::history::History;
use crate::search::SortMode;
use crate::store::Store;

pub enum Outcome {
    Quit,
    Copied {
        name: String,
        history_error: Option<String>,
    },
}

pub struct PickerState {
    pub store: Store,
    pub history: History,
    pub names: Vec<String>,
    pub sort: SortMode,
    pub outcome: Outcome,
}

impl PickerState {
    pub fn new(store: Store, history: History) -> Self {
        let names = store.entry_names();
        Self {
            store,
            history,
            names,
            sort: SortMode::default(),
            outcome: Outcome::Quit,
        }
    }
}
