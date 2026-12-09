use std::cmp::Ordering;

use super::frecency::frecency;
use super::matcher::{match_scores, MatchRank};
use crate::history::UsageRecords;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortMode {
    #[default]
    Smart,
    Alphabetical,
}

impl SortMode {
    pub fn toggled(self) -> Self {
        match self {
            SortMode::Smart => SortMode::Alphabetical,
            SortMode::Alphabetical => SortMode::Smart,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            SortMode::Smart => "smart",
            SortMode::Alphabetical => "A–Z",
        }
    }
}

pub fn rank(
    names: &[String],
    query: &str,
    mode: SortMode,
    usage: &UsageRecords,
    now: u64,
) -> Vec<usize> {
    let scored: Vec<(usize, MatchRank)> = if query.is_empty() {
        (0..names.len())
            .map(|index| (index, MatchRank::default()))
            .collect()
    } else {
        match_scores(query, names)
    };
    let use_score: Vec<Option<f64>> = names
        .iter()
        .map(|name| usage.get(name).map(|record| frecency(record, now)))
        .collect();
    let by_name = |left: usize, right: usize| names[left].cmp(&names[right]);
    let by_use = |left: usize, right: usize| match (use_score[left], use_score[right]) {
        (Some(left), Some(right)) => right.total_cmp(&left),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    };

    let mut order = scored;
    match mode {
        SortMode::Smart => order.sort_by(|(left, left_score), (right, right_score)| {
            right_score
                .cmp(left_score)
                .then_with(|| by_use(*left, *right))
                .then_with(|| by_name(*left, *right))
        }),
        SortMode::Alphabetical => order.sort_by(|(left, _), (right, _)| by_name(*left, *right)),
    }
    order.into_iter().map(|(index, _)| index).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::Usage;

    const DAY: u64 = 24 * 60 * 60;
    const NOW: u64 = 1_000 * DAY;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|name| name.to_string()).collect()
    }

    fn usage(records: &[(&str, u32, u64)]) -> UsageRecords {
        records
            .iter()
            .map(|(name, count, last_picked)| {
                (
                    name.to_string(),
                    Usage {
                        count: *count,
                        last_picked: *last_picked,
                    },
                )
            })
            .collect()
    }

    fn ranked(list: &[&str], query: &str, mode: SortMode, records: &UsageRecords) -> Vec<String> {
        let names = names(list);
        rank(&names, query, mode, records, NOW)
            .into_iter()
            .map(|index| names[index].clone())
            .collect()
    }

    #[test]
    fn empty_query_orders_by_frecency_then_unused_alphabetically() {
        let records = usage(&[("work/github", 5, NOW - DAY), ("bank", 1, NOW - 2 * DAY)]);
        let list = ["zoo", "bank", "apple", "work/github", "mail"];
        assert_eq!(
            ranked(&list, "", SortMode::Smart, &records),
            vec!["work/github", "bank", "apple", "mail", "zoo"]
        );
    }

    #[test]
    fn recency_outranks_an_equal_count() {
        let records = usage(&[("older", 2, NOW - 20 * DAY), ("newer", 2, NOW - DAY)]);
        assert_eq!(
            ranked(&["older", "newer"], "", SortMode::Smart, &records),
            vec!["newer", "older"]
        );
    }

    #[test]
    fn repeated_recent_picks_overtake_an_older_favourite() {
        let mut records = usage(&[("favourite", 20, NOW - 30 * DAY), ("newcomer", 1, NOW)]);
        let list = ["favourite", "newcomer"];
        assert_eq!(
            ranked(&list, "", SortMode::Smart, &records),
            vec!["favourite", "newcomer"]
        );
        records.insert(
            "newcomer".to_string(),
            Usage {
                count: 4,
                last_picked: NOW,
            },
        );
        assert_eq!(
            ranked(&list, "", SortMode::Smart, &records),
            vec!["newcomer", "favourite"]
        );
    }

    #[test]
    fn history_for_removed_entries_is_ignored() {
        let records = usage(&[("gone", 50, NOW)]);
        assert_eq!(
            ranked(&["b", "a"], "", SortMode::Smart, &records),
            vec!["a", "b"]
        );
    }

    #[test]
    fn match_quality_comes_before_frecency() {
        let records = usage(&[("mail/gaming-site", 30, NOW)]);
        let list = ["mail/gaming-site", "mail/legit", "bank"];
        assert_eq!(
            ranked(&list, "git", SortMode::Smart, &records),
            vec!["mail/legit", "mail/gaming-site"]
        );
    }

    #[test]
    fn contiguous_match_outranks_a_favourite_scattered_one() {
        let list = ["go/indigo-tracker", "work/git", "bank"];
        assert_eq!(
            ranked(&list, "git", SortMode::Smart, &UsageRecords::new()),
            vec!["work/git", "go/indigo-tracker"]
        );
        let records = usage(&[("go/indigo-tracker", 30, NOW)]);
        assert_eq!(
            ranked(&list, "git", SortMode::Smart, &records),
            vec!["work/git", "go/indigo-tracker"]
        );
    }

    #[test]
    fn frecency_breaks_ties_between_equal_match_scores() {
        let list = ["home/github", "work/github"];
        assert_eq!(
            ranked(&list, "github", SortMode::Smart, &UsageRecords::new()),
            vec!["home/github", "work/github"]
        );
        let records = usage(&[("work/github", 1, NOW)]);
        assert_eq!(
            ranked(&list, "github", SortMode::Smart, &records),
            vec!["work/github", "home/github"]
        );
    }

    #[test]
    fn alphabetical_mode_sorts_by_name_and_still_filters() {
        let records = usage(&[("work/github", 9, NOW)]);
        let list = ["work/github", "personal/email", "bank"];
        assert_eq!(
            ranked(&list, "", SortMode::Alphabetical, &records),
            vec!["bank", "personal/email", "work/github"]
        );
        let list = ["work/github", "home/gh-notes", "bank"];
        assert_eq!(
            ranked(&list, "gh", SortMode::Alphabetical, &records),
            vec!["home/gh-notes", "work/github"]
        );
    }

    #[test]
    fn spaces_in_the_query_are_matched_in_both_modes() {
        let list = ["work/team email", "work/team-note"];
        for mode in [SortMode::Smart, SortMode::Alphabetical] {
            assert_eq!(
                ranked(&list, "work/team ", mode, &UsageRecords::new()),
                vec!["work/team email"]
            );
            assert_eq!(
                ranked(&list, " ", mode, &UsageRecords::new()),
                vec!["work/team email"]
            );
        }
    }

    #[test]
    fn sort_mode_toggles_and_names_itself() {
        assert_eq!(SortMode::default(), SortMode::Smart);
        assert_eq!(SortMode::Smart.toggled(), SortMode::Alphabetical);
        assert_eq!(SortMode::Alphabetical.toggled(), SortMode::Smart);
        assert_eq!(SortMode::Alphabetical.label(), "A–Z");
    }
}
