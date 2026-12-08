mod entries;
mod kinds;
mod pass;
mod setup;

use std::path::{Path, PathBuf};

pub use entries::{folder_of, leaf_of, Entry};
pub use kinds::EntryKind;
pub use pass::PassError;
pub use setup::{list_secret_keys, SecretKey};

use kinds::KindIndex;
use pass::PassCli;

pub struct Store {
    root: PathBuf,
    cli: PassCli,
    kinds: KindIndex,
}

impl Store {
    pub fn default_location() -> PathBuf {
        if let Some(dir) = std::env::var_os("PASSWORD_STORE_DIR") {
            return PathBuf::from(dir);
        }
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".password-store")
    }

    pub fn open(root: PathBuf) -> Self {
        let kinds = KindIndex::load(&root);
        let cli = PassCli::new(root.clone());
        Self { root, cli, kinds }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn is_initialized(&self) -> bool {
        self.root.join(".gpg-id").is_file()
    }

    pub fn git_enabled(&self) -> bool {
        self.root.join(".git").exists()
    }

    pub fn entries(&self) -> Vec<Entry> {
        entries::scan(&self.root)
            .into_iter()
            .map(|name| {
                let kind = self.kinds.get(&name);
                Entry { name, kind }
            })
            .collect()
    }

    pub fn folders(&self) -> Vec<String> {
        entries::scan_folders(&self.root)
    }

    pub fn contains(&self, name: &str) -> bool {
        entries::entry_file(&self.root, name).is_file()
    }

    pub fn initialize(&mut self, key_id: &str) -> Result<(), PassError> {
        self.cli.init(key_id)
    }

    pub fn initialize_git(&mut self) -> Result<(), PassError> {
        self.cli.git(&["init"])?;
        self.kinds.commit_if_tracked(&self.cli)
    }

    pub fn decrypt(&self, name: &str) -> Result<Vec<u8>, PassError> {
        self.cli.show(name)
    }

    pub fn write(&mut self, name: &str, contents: &[u8], kind: EntryKind) -> Result<(), PassError> {
        self.cli.insert(name, contents)?;
        self.set_kind(name, kind)
    }

    pub fn rename(&mut self, from: &str, to: &str) -> Result<(), PassError> {
        self.cli.mv(from, to)?;
        let kind = self.kinds.get(from);
        self.kinds.remove(from);
        self.set_kind(to, kind)
    }

    pub fn remove(&mut self, name: &str) -> Result<(), PassError> {
        self.cli.rm(name)?;
        self.kinds.remove(name);
        self.kinds.save_and_commit(&self.root, &self.cli)
    }

    pub fn set_kind(&mut self, name: &str, kind: EntryKind) -> Result<(), PassError> {
        if self.kinds.get(name) == kind && self.kinds.knows(name) {
            return Ok(());
        }
        self.kinds.set(name, kind);
        self.kinds.save_and_commit(&self.root, &self.cli)
    }

    pub fn learn_kind(&mut self, name: &str, contents: &[u8]) -> EntryKind {
        let kind = self.kinds.get(name).refine_from_contents(contents);
        let _ = self.set_kind(name, kind);
        kind
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs pass, gpg, and PASSM_TEST_GPG_ID"]
    fn writes_reads_renames_and_removes_through_pass() {
        let key = std::env::var("PASSM_TEST_GPG_ID").expect("PASSM_TEST_GPG_ID");
        let root = tempfile::tempdir().unwrap();
        let mut store = Store::open(root.path().join("store"));
        assert!(!store.is_initialized());
        store.initialize(&key).unwrap();
        store.initialize_git().unwrap();
        assert!(store.is_initialized() && store.git_enabled());

        store.write("work/github", b"hunter2\nuser: me\n", EntryKind::Password).unwrap();
        store.write("work/files/blob", &[0, 159, 146, 150], EntryKind::File).unwrap();
        assert_eq!(store.decrypt("work/github").unwrap(), b"hunter2\nuser: me\n");
        assert_eq!(store.decrypt("work/files/blob").unwrap(), vec![0, 159, 146, 150]);

        store.rename("work/files/blob", "archive/blob").unwrap();
        let reopened = Store::open(store.root().to_path_buf());
        let names: Vec<(String, EntryKind)> =
            reopened.entries().into_iter().map(|entry| (entry.name, entry.kind)).collect();
        assert_eq!(
            names,
            vec![
                ("archive/blob".to_string(), EntryKind::File),
                ("work/github".to_string(), EntryKind::Password),
            ]
        );

        store.remove("work/github").unwrap();
        assert!(!store.contains("work/github"));
    }
}
