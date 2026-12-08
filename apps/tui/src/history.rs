use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Usage {
    pub count: u32,
    pub last_picked: u64,
}

pub type UsageRecords = BTreeMap<String, Usage>;

pub struct History {
    path: PathBuf,
    records: UsageRecords,
}

impl History {
    pub fn default_path() -> Option<PathBuf> {
        dirs::data_dir().map(|dir| dir.join("passm").join("history.json"))
    }

    pub fn load(path: PathBuf) -> Self {
        let records = std::fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Self { path, records }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn records(&self) -> &UsageRecords {
        &self.records
    }

    pub fn record_pick(&mut self, name: &str, now: u64) {
        let usage = self.records.entry(name.to_string()).or_default();
        usage.count = usage.count.saturating_add(1);
        usage.last_picked = now;
    }

    pub fn save(&self) -> std::io::Result<()> {
        let parent = self.path.parent().unwrap_or(Path::new("."));
        std::fs::create_dir_all(parent)?;
        let json = serde_json::to_vec_pretty(&self.records).map_err(std::io::Error::other)?;
        let staging = parent.join(format!(".history.json.{}.tmp", std::process::id()));
        std::fs::write(&staging, json)?;
        std::fs::rename(&staging, &self.path).inspect_err(|_| {
            let _ = std::fs::remove_file(&staging);
        })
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

    fn temp_history() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("passm").join("history.json");
        (dir, path)
    }

    #[test]
    fn round_trips_through_a_file() {
        let (_dir, path) = temp_history();
        let mut history = History::load(path.clone());
        history.record_pick("work/github", 1_000);
        history.record_pick("work/github", 2_000);
        history.record_pick("bank", 1_500);
        history.save().unwrap();

        let reloaded = History::load(path.clone());
        assert_eq!(
            reloaded.records()["work/github"],
            Usage {
                count: 2,
                last_picked: 2_000
            }
        );
        assert_eq!(
            reloaded.records()["bank"],
            Usage {
                count: 1,
                last_picked: 1_500
            }
        );
        let leftovers: Vec<_> = std::fs::read_dir(path.parent().unwrap()).unwrap().collect();
        assert_eq!(leftovers.len(), 1);
    }

    #[test]
    fn missing_file_loads_as_empty() {
        let (_dir, path) = temp_history();
        assert!(History::load(path).records().is_empty());
    }

    #[test]
    fn malformed_file_loads_as_empty() {
        let (_dir, path) = temp_history();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        for contents in ["not json", "[1, 2]", "{\"a\": {\"count\": \"x\"}}"] {
            std::fs::write(&path, contents).unwrap();
            assert!(History::load(path.clone()).records().is_empty());
        }
    }

    #[test]
    fn recording_a_pick_increments_count_and_sets_time() {
        let (_dir, path) = temp_history();
        let mut history = History::load(path);
        history.record_pick("bank", 10);
        assert_eq!(
            history.records()["bank"],
            Usage {
                count: 1,
                last_picked: 10
            }
        );
        history.record_pick("bank", 20);
        assert_eq!(
            history.records()["bank"],
            Usage {
                count: 2,
                last_picked: 20
            }
        );
    }

    #[test]
    fn saved_json_holds_only_names_counts_and_times() {
        let (_dir, path) = temp_history();
        let mut history = History::load(path.clone());
        history.record_pick("work/github", 42);
        history.save().unwrap();

        let saved: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        let entries = saved.as_object().unwrap();
        assert_eq!(entries.keys().collect::<Vec<_>>(), vec!["work/github"]);
        let usage = entries["work/github"].as_object().unwrap();
        assert_eq!(
            usage.keys().collect::<Vec<_>>(),
            vec!["count", "last_picked"]
        );
        assert_eq!(usage["count"], 1);
        assert_eq!(usage["last_picked"], 42);
    }
}
