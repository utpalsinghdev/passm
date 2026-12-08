use frizbee::{CaseMatching, Config, Matcher};

pub fn match_scores(query: &str, names: &[String]) -> Vec<(usize, u16)> {
    let config = Config::default()
        .casing(CaseMatching::Ignore)
        .max_typos(Some(0));
    let mut matcher = Matcher::new(query, &config);
    matcher
        .match_list(names)
        .into_iter()
        .map(|found| (found.index as usize, found.score))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|name| name.to_string()).collect()
    }

    fn matched(query: &str, list: &[&str]) -> Vec<String> {
        let names = names(list);
        let mut found: Vec<String> = match_scores(query, &names)
            .into_iter()
            .map(|(index, _)| names[index].clone())
            .collect();
        found.sort();
        found
    }

    #[test]
    fn ignores_case() {
        let list = ["work/GitHub", "bank"];
        assert_eq!(matched("GH", &list), vec!["work/GitHub"]);
        assert_eq!(matched("github", &list), vec!["work/GitHub"]);
    }

    #[test]
    fn matches_letters_in_order_even_when_apart() {
        let list = ["work/github", "personal/email", "bank"];
        assert_eq!(matched("gh", &list), vec!["work/github"]);
        assert_eq!(matched("pml", &list), vec!["personal/email"]);
    }

    #[test]
    fn matches_against_the_folder_path() {
        let list = ["work/github", "personal/github", "bank"];
        assert_eq!(matched("wrk/gh", &list), vec!["work/github"]);
    }

    #[test]
    fn hides_entries_that_do_not_match() {
        let list = ["work/github", "personal/email", "bank"];
        assert_eq!(matched("hg", &list), Vec::<String>::new());
        assert_eq!(matched("zzz", &list), Vec::<String>::new());
    }

    #[test]
    fn contiguous_match_outranks_a_scattered_one() {
        let names = names(&["mail/gaming-site", "mail/legit"]);
        let scores = match_scores("git", &names);
        let score_of = |wanted: usize| scores.iter().find(|(index, _)| *index == wanted).unwrap().1;
        assert!(score_of(1) > score_of(0));
    }
}
