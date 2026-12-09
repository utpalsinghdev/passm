use crate::history::History;
use crate::search::SortMode;
use crate::store::{EntryKind, Store};
use std::collections::BTreeMap;

pub enum Outcome {
    Quit,
    Copied {
        name: String,
        history_error: Option<String>,
    },
}

pub enum ExternalTask {
    Copy(String),
    Edit(String),
    Git,
    Update,
    CreateKey,
}

pub struct SetupOptions {
    pub recipient: String,
    pub git: bool,
}

pub struct PickerState {
    pub store: Store,
    pub history: History,
    pub names: Vec<String>,
    pub kinds: BTreeMap<String, EntryKind>,
    pub query: String,
    pub sort: SortMode,
    pub outcome: Outcome,
    pub folders: bool,
    pub folder: String,
    pub pending: Option<ExternalTask>,
    pub setup: SetupOptions,
}

impl PickerState {
    pub fn kind(&self, name: &str) -> EntryKind {
        self.kinds.get(name).copied().unwrap_or(EntryKind::Password)
    }

    pub fn new(store: Store, history: History, names: Vec<String>) -> Self {
        Self {
            store,
            history,
            names,
            kinds: BTreeMap::new(),
            query: String::new(),
            sort: SortMode::default(),
            outcome: Outcome::Quit,
            folders: false,
            folder: String::new(),
            pending: None,
            setup: SetupOptions {
                recipient: String::new(),
                git: true,
            },
        }
    }
}
