use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

const HALF_LIFE_HOURS: f64 = 24.0 * 7.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Usage {
    pub count: u32,
    pub last_picked: u64,
}

#[derive(Default, Serialize, Deserialize)]
struct HistoryFile {
    stores: BTreeMap<String, BTreeMap<String, Usage>>,
}

pub struct UsageHistory {
    path: PathBuf,
    store_key: String,
    file: HistoryFile,
}

impl UsageHistory {
    pub fn default_path() -> PathBuf {
        if let Some(path) = std::env::var_os("PASSM_HISTORY_FILE") {
            return PathBuf::from(path);
        }
        dirs::data_local_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("passm")
            .join("history.json")
    }

    pub fn load(path: PathBuf, store_root: &Path) -> Self {
        let file = std::fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        let store_key = std::fs::canonicalize(store_root)
            .unwrap_or_else(|_| store_root.to_path_buf())
            .to_string_lossy()
            .into_owned();
        Self { path, store_key, file }
    }

    pub fn usage(&self, name: &str) -> Usage {
        self.records()
            .and_then(|records| records.get(name))
            .copied()
            .unwrap_or_default()
    }

    pub fn frecency(&self, name: &str, now: u64) -> f64 {
        let usage = self.usage(name);
        if usage.count == 0 {
            return 0.0;
        }
        let age_hours = now.saturating_sub(usage.last_picked) as f64 / 3600.0;
        f64::from(usage.count) * 0.5_f64.powf(age_hours / HALF_LIFE_HOURS)
    }

    pub fn record_pick(&mut self, name: &str, now: u64) -> std::io::Result<()> {
        let usage = self.records_mut().entry(name.to_string()).or_default();
        usage.count = usage.count.saturating_add(1);
        usage.last_picked = now;
        self.save()
    }

    pub fn rename(&mut self, from: &str, to: &str) -> std::io::Result<()> {
        let records = self.records_mut();
        if let Some(usage) = records.remove(from) {
            records.insert(to.to_string(), usage);
        }
        self.save()
    }

    pub fn forget(&mut self, name: &str) -> std::io::Result<()> {
        self.records_mut().remove(name);
        self.save()
    }

    fn records(&self) -> Option<&BTreeMap<String, Usage>> {
        self.file.stores.get(&self.store_key)
    }

    fn records_mut(&mut self) -> &mut BTreeMap<String, Usage> {
        self.file.stores.entry(self.store_key.clone()).or_default()
    }

    fn save(&self) -> std::io::Result<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_vec_pretty(&self.file).map_err(std::io::Error::other)?;
        let staging = self.path.with_extension("json.tmp");
        std::fs::write(&staging, json)?;
        std::fs::rename(staging, &self.path)
    }
}

pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR: u64 = 3600;
    const DAY: u64 = 24 * HOUR;

    fn history() -> (tempfile::TempDir, UsageHistory) {
        let dir = tempfile::tempdir().unwrap();
        let history = UsageHistory::load(dir.path().join("history.json"), dir.path());
        (dir, history)
    }

    #[test]
    fn persists_counts_and_last_pick_between_launches() {
        let (dir, mut history) = history();
        history.record_pick("work/github", 1_000).unwrap();
        history.record_pick("work/github", 2_000).unwrap();
        let reloaded = UsageHistory::load(dir.path().join("history.json"), dir.path());
        assert_eq!(reloaded.usage("work/github"), Usage { count: 2, last_picked: 2_000 });
        let saved = std::fs::read_to_string(dir.path().join("history.json")).unwrap();
        assert!(!saved.contains("hunter2"));
    }

    #[test]
    fn repeated_recent_use_overtakes_an_older_favorite() {
        let (_dir, mut history) = history();
        let now = 100 * DAY;
        for _ in 0..20 {
            history.record_pick("old/favorite", now - 30 * DAY).unwrap();
        }
        history.record_pick("new/site", now).unwrap();
        let single = history.frecency("new/site", now);
        assert!(single > 0.0 && single < history.frecency("old/favorite", now));
        for _ in 0..4 {
            history.record_pick("new/site", now).unwrap();
        }
        assert!(history.frecency("new/site", now) > history.frecency("old/favorite", now));
    }

    #[test]
    fn renaming_keeps_usage() {
        let (_dir, mut history) = history();
        history.record_pick("a", 10).unwrap();
        history.rename("a", "b").unwrap();
        assert_eq!(history.usage("a").count, 0);
        assert_eq!(history.usage("b").count, 1);
    }
}
