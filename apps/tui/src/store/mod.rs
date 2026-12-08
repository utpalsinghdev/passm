mod discovery;
mod listing;
mod name;
mod pass;

use std::path::{Path, PathBuf};

pub use discovery::DiscoveryError;
pub use listing::ListError;
pub use name::printable_path;
pub use pass::DecryptError;

pub struct Store {
    root: PathBuf,
}

impl Store {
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
        pass::show_password(&self.root, name, &name::decode(name))
    }
}
