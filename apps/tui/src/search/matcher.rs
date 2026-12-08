use std::collections::HashMap;

use frizbee::{CaseMatching, Config, Matcher};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct MatchQuality {
    pub score: u16,
    pub exact: bool,
}

pub fn match_names(query: &str, names: &[&str]) -> HashMap<usize, MatchQuality> {
    let config = Config::default()
        .casing(CaseMatching::Ignore)
        .max_typos(Some(0));
    let mut matcher = Matcher::new(query, &config);
    let leaves: Vec<&str> = names
        .iter()
        .map(|name| name.rsplit_once('/').map_or(*name, |(_, leaf)| leaf))
        .collect();
    let mut best: HashMap<usize, MatchQuality> = HashMap::new();
    for found in matcher.match_list(names).into_iter().chain(matcher.match_list(&leaves)) {
        let quality = MatchQuality { score: found.score, exact: found.exact };
        best.entry(found.index as usize)
            .and_modify(|current| *current = (*current).max(quality))
            .or_insert(quality);
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matched(query: &str, names: &[&str]) -> Vec<String> {
        let mut found: Vec<String> = match_names(query, names)
            .keys()
            .map(|index| names[*index].to_string())
            .collect();
        found.sort();
        found
    }

    #[test]
    fn matches_letters_in_order_across_names_and_paths() {
        let names = ["work/github", "personal/email", "work/gitlab"];
        assert_eq!(matched("gh", &names), vec!["work/github"]);
        assert_eq!(matched("wrk/gh", &names), vec!["work/github"]);
        assert_eq!(matched("GH", &names), vec!["work/github"]);
        assert!(matched("hg", &names).is_empty());
    }

    #[test]
    fn prefers_contiguous_matches_over_scattered_ones() {
        let names = ["go/indigo-tracker", "work/git"];
        let found = match_names("git", &names);
        assert!(found[&1] > found[&0]);
    }
}
