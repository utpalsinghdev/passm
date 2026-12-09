mod discovery;
mod listing;
mod name;
mod operations;
mod pass;
mod revisions;
mod setup;
pub use setup::{create_secret_key, list_secret_keys};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    Password,
    Totp,
    File,
}

pub struct Revision {
    pub commit: String,
    pub summary: String,
}
pub struct SecretKey {
    pub fingerprint: String,
    pub user_id: String,
}

use std::path::{Path, PathBuf};

pub use discovery::DiscoveryError;
pub use listing::ListError;
pub use name::printable_path;
pub use pass::DecryptError;

pub struct Store {
    root: PathBuf,
}

impl Store {
    pub fn at(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn is_initialized(&self) -> bool {
        operations::safe_path(&self.root.join(".gpg-id")).is_ok()
            && Self::discover(Some(self.root.clone().into_os_string()), None).is_ok()
    }
    pub fn discover(
        env_value: Option<std::ffi::OsString>,
        home: Option<PathBuf>,
    ) -> Result<Self, DiscoveryError> {
        discovery::find_initialized(env_value, home).map(|root| Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn entry_names(&self) -> Result<Vec<String>, ListError> {
        listing::entry_names(&self.root)
    }

    pub fn decrypt_password(&self, name: &str) -> Result<String, DecryptError> {
        self.entry_path(name)
            .map_err(pass::DecryptError::CouldNotRun)?;
        pass::show_password(&self.root, name, &name::decode(name))
    }
}
