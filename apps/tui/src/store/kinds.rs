use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::pass::{PassCli, PassError};

const INDEX_PATH: &str = ".passm/kinds.json";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryKind {
    #[default]
    Password,
    Totp,
    File,
}

impl EntryKind {
    pub fn refine_from_contents(self, contents: &[u8]) -> EntryKind {
        if self == EntryKind::File {
            return self;
        }
        match std::str::from_utf8(contents) {
            Err(_) => EntryKind::File,
            Ok(text) if text.lines().any(|line| line.trim().starts_with("otpauth://totp/")) => {
                EntryKind::Totp
            }
            Ok(_) => EntryKind::Password,
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
pub struct KindIndex {
    entries: BTreeMap<String, EntryKind>,
}

impl KindIndex {
    pub fn load(root: &Path) -> Self {
        std::fs::read(root.join(INDEX_PATH))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn get(&self, name: &str) -> EntryKind {
        self.entries.get(name).copied().unwrap_or_default()
    }

    pub fn knows(&self, name: &str) -> bool {
        self.entries.contains_key(name)
    }

    pub fn set(&mut self, name: &str, kind: EntryKind) {
        self.entries.insert(name.to_string(), kind);
    }

    pub fn remove(&mut self, name: &str) {
        self.entries.remove(name);
    }

    pub fn save_and_commit(&self, root: &Path, cli: &PassCli) -> Result<(), PassError> {
        let path = index_file(root);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(io_error)?;
        }
        let json = serde_json::to_vec_pretty(self).map_err(|error| PassError(error.to_string()))?;
        std::fs::write(&path, json).map_err(io_error)?;
        self.commit_if_tracked(cli)
    }

    pub fn commit_if_tracked(&self, cli: &PassCli) -> Result<(), PassError> {
        if cli.git(&["rev-parse", "--git-dir"]).is_err() {
            return Ok(());
        }
        cli.git(&["add", "--", INDEX_PATH])?;
        if cli.git(&["diff", "--cached", "--quiet", "--", INDEX_PATH]).is_ok() {
            return Ok(());
        }
        cli.git(&["commit", "--quiet", "-m", "Update passm entry kinds", "--", INDEX_PATH])
            .map(drop)
    }
}

fn index_file(root: &Path) -> PathBuf {
    root.join(INDEX_PATH)
}

fn io_error(error: std::io::Error) -> PassError {
    PassError(format!("could not save entry kinds: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_totp_and_binary_contents() {
        let totp = b"otpauth://totp/GitHub:me?secret=JBSWY3DPEHPK3PXP\n";
        assert_eq!(EntryKind::Password.refine_from_contents(totp), EntryKind::Totp);
        assert_eq!(EntryKind::Password.refine_from_contents(&[0xff, 0x00, 0xfe]), EntryKind::File);
        assert_eq!(EntryKind::Password.refine_from_contents(b"hunter2\n"), EntryKind::Password);
        assert_eq!(EntryKind::File.refine_from_contents(b"plain text file"), EntryKind::File);
    }

    #[test]
    fn index_round_trips_through_disk() {
        let root = tempfile::tempdir().unwrap();
        let cli = PassCli::new(root.path().to_path_buf());
        let mut index = KindIndex::default();
        index.set("work/github-2fa", EntryKind::Totp);
        index.save_and_commit(root.path(), &cli).unwrap();
        let loaded = KindIndex::load(root.path());
        assert_eq!(loaded.get("work/github-2fa"), EntryKind::Totp);
        assert_eq!(loaded.get("missing"), EntryKind::Password);
    }
}
