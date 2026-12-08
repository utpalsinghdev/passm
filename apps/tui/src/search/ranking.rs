use std::cmp::Ordering;

use super::history::UsageHistory;
use super::matcher::match_names;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortMode {
    #[default]
    Smart,
    Alphabetical,
}

impl SortMode {
    pub fn toggled(self) -> SortMode {
        match self {
            SortMode::Smart => SortMode::Alphabetical,
            SortMode::Alphabetical => SortMode::Smart,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            SortMode::Smart => "smart",
            SortMode::Alphabetical => "a-z",
        }
    }
}

pub fn rank(names: &[&str], query: &str, mode: SortMode, history: &UsageHistory, now: u64) -> Vec<usize> {
    let query = query.trim();
    let frecency: Vec<f64> = names.iter().map(|name| history.frecency(name, now)).collect();
    let alphabetical = |left: &usize, right: &usize| names[*left].cmp(names[*right]);
    let by_use = |left: &usize, right: &usize| {
        frecency[*right]
            .partial_cmp(&frecency[*left])
            .unwrap_or(Ordering::Equal)
    };

    if query.is_empty() {
        let mut order: Vec<usize> = (0..names.len()).collect();
        match mode {
            SortMode::Smart => order.sort_by(|a, b| by_use(a, b).then_with(|| alphabetical(a, b))),
            SortMode::Alphabetical => order.sort_by(alphabetical),
        }
        return order;
    }

    let matches = match_names(query, names);
    let mut order: Vec<usize> = matches.keys().copied().collect();
    match mode {
        SortMode::Smart => order.sort_by(|a, b| {
            matches[b]
                .cmp(&matches[a])
                .then_with(|| by_use(a, b))
                .then_with(|| alphabetical(a, b))
        }),
        SortMode::Alphabetical => order.sort_by(alphabetical),
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ranked(names: &[&str], query: &str, mode: SortMode, history: &UsageHistory) -> Vec<String> {
        rank(names, query, mode, history, 1_000_000)
            .into_iter()
            .map(|index| names[index].to_string())
            .collect()
    }

    fn empty_history() -> (tempfile::TempDir, UsageHistory) {
        let dir = tempfile::tempdir().unwrap();
        let history = UsageHistory::load(dir.path().join("h.json"), dir.path());
        (dir, history)
    }

    #[test]
    fn empty_query_puts_most_used_first() {
        let (_dir, mut history) = empty_history();
        history.record_pick("b/bank", 1_000_000).unwrap();
        let names = ["a/alpha", "b/bank", "c/chat"];
        assert_eq!(ranked(&names, "", SortMode::Smart, &history), vec!["b/bank", "a/alpha", "c/chat"]);
        assert_eq!(ranked(&names, "", SortMode::Alphabetical, &history), vec!["a/alpha", "b/bank", "c/chat"]);
    }

    #[test]
    fn query_ranks_match_quality_before_usage() {
        let (_dir, mut history) = empty_history();
        for _ in 0..10 {
            history.record_pick("go/indigo-tracker", 1_000_000).unwrap();
        }
        let names = ["go/indigo-tracker", "work/git", "personal/email"];
        assert_eq!(
            ranked(&names, "git", SortMode::Smart, &history),
            vec!["work/git", "go/indigo-tracker"]
        );
    }

    #[test]
    fn usage_breaks_ties_between_equal_matches() {
        let (_dir, mut history) = empty_history();
        history.record_pick("work/github", 1_000_000).unwrap();
        let names = ["home/github", "work/github"];
        assert_eq!(
            ranked(&names, "github", SortMode::Smart, &history),
            vec!["work/github", "home/github"]
        );
    }
}
