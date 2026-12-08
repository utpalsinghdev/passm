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

pub enum ExternalTask {
    Edit(String),
    Git,
}

pub struct PickerState {
    pub store: Store,
    pub history: History,
    pub names: Vec<String>,
    pub sort: SortMode,
    pub outcome: Outcome,
    pub folders: bool,
    pub folder: String,
    pub pending: Option<ExternalTask>,
}

impl PickerState {
    pub fn new(store: Store, history: History, names: Vec<String>) -> Self {
        Self {
            store,
            history,
            names,
            sort: SortMode::default(),
            outcome: Outcome::Quit,
            folders: false,
            folder: String::new(),
            pending: None,
        }
    }
}
