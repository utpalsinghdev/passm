use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

pub fn cells(text: &str) -> usize {
    text.width()
}

pub fn keep_end(text: &str, width: usize) -> String {
    if cells(text) <= width {
        return text.to_string();
    }
    if width == 0 {
        return String::new();
    }
    format!("…{}", take_end(text, width - 1))
}

pub fn keep_middle(text: &str, width: usize) -> String {
    if cells(text) <= width {
        return text.to_string();
    }
    if width == 0 {
        return String::new();
    }
    let head = (width - 1) / 2;
    format!(
        "{}…{}",
        take_start(text, head),
        take_end(text, width - 1 - head)
    )
}

pub fn keep_from(text: &str, start: usize, width: usize) -> String {
    if cells(text) <= width {
        return text.to_string();
    }
    if width < 2 {
        return keep_end(text, width);
    }
    let rest = &text[start..];
    if cells(rest) < width {
        let head = take_start(&text[..start], width - 1 - cells(rest));
        return format!("{head}…{rest}");
    }
    format!("…{}…", take_start(rest, width - 2))
}

pub fn first_difference(name: &str, others: &[&str]) -> Option<usize> {
    let start = others
        .iter()
        .filter(|other| **other != name)
        .map(|other| {
            name.grapheme_indices(true)
                .zip(other.graphemes(true))
                .find(|((_, left), right)| left != right)
                .map_or(name.len(), |((index, _), _)| index)
        })
        .max()?;
    (start > 0 && start < name.len()).then_some(start)
}

pub fn fit_lines(
    text: &str,
    focus: Option<usize>,
    first_room: usize,
    width: usize,
    max_lines: usize,
) -> Vec<String> {
    let mut budget = first_room + width * max_lines.saturating_sub(1);
    loop {
        let short = match focus {
            Some(start) => keep_from(text, start, budget),
            None => keep_middle(text, budget),
        };
        let lines = wrap(&short, first_room, width);
        if lines.len() <= max_lines || budget == 0 {
            return lines;
        }
        budget -= 1;
    }
}

fn wrap(text: &str, first_room: usize, width: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    let mut room = first_room;
    for grapheme in text.graphemes(true) {
        let size = cells(grapheme);
        if size > room && !(room == width && lines.len() > 1) {
            lines.push(String::new());
            room = width;
        }
        lines
            .last_mut()
            .expect("there is always a line")
            .push_str(grapheme);
        room = room.saturating_sub(size);
    }
    lines
}

fn take_start(text: &str, room: usize) -> &str {
    let mut room = room;
    let mut end = 0;
    for (index, grapheme) in text.grapheme_indices(true) {
        let size = cells(grapheme);
        if size > room {
            break;
        }
        room -= size;
        end = index + grapheme.len();
    }
    &text[..end]
}

fn take_end(text: &str, room: usize) -> &str {
    let mut room = room;
    let mut start = text.len();
    for (index, grapheme) in text.grapheme_indices(true).rev() {
        let size = cells(grapheme);
        if size > room {
            break;
        }
        room -= size;
        start = index;
    }
    &text[start..]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_text_that_fits() {
        assert_eq!(keep_end("work/github", 11), "work/github");
        assert_eq!(keep_end("work/github", 40), "work/github");
    }

    #[test]
    fn drops_the_start_so_the_entry_name_stays_visible() {
        let eu = keep_end("accounts/finance/production/identity-provider/admin-eu", 20);
        let us = keep_end("accounts/finance/production/identity-provider/admin-us", 20);
        assert_eq!(eu, "…y-provider/admin-eu");
        assert_ne!(eu, us);
        assert_eq!(cells(&eu), 20);
    }

    #[test]
    fn counts_terminal_cells_for_wide_characters() {
        let folder = "系統".repeat(12);
        let readonly = keep_end(&format!("{folder}/repository-readonly"), 30);
        let release = keep_end(&format!("{folder}/repository-release"), 30);
        assert_eq!(readonly, "…系統系統/repository-readonly");
        assert!(release.ends_with("/repository-release"));
        assert!(cells(&readonly) <= 30 && cells(&release) <= 30);
    }

    #[test]
    fn never_splits_a_grapheme() {
        assert_eq!(keep_end("xae\u{301}b", 3), "…e\u{301}b");
        assert_eq!(keep_end("日本", 2), "…");
    }

    #[test]
    fn keeps_both_ends_when_cutting_the_middle() {
        assert_eq!(keep_middle("work/github", 11), "work/github");
        assert_eq!(
            keep_middle("accounts/production/admin-eu", 15),
            "account…dmin-eu"
        );
        assert_eq!(cells(&keep_middle(&"系".repeat(20), 9)), 9);
    }

    #[test]
    fn fits_a_long_name_into_a_few_lines() {
        let name = format!("{}/admin-eu", "department/production".repeat(10));
        let lines = fit_lines(&name, None, 7, 16, 2);
        assert_eq!(lines.len(), 2);
        assert!(cells(&lines[0]) <= 7 && cells(&lines[1]) <= 16);
        assert!(lines[0].starts_with("depart") && lines[1].ends_with("admin-eu"));
        assert!(lines[1].contains('…'));
        assert_eq!(fit_lines("bank", None, 7, 16, 2), vec!["bank"]);
        assert_eq!(
            fit_lines("work/github", None, 7, 16, 2),
            vec!["work/gi", "thub"]
        );
    }

    #[test]
    fn wraps_wide_characters_without_overflowing_a_line() {
        let lines = fit_lines(&"系".repeat(20), None, 5, 6, 3);
        assert_eq!(lines.len(), 3);
        assert!(lines.iter().all(|line| cells(line) <= 6));
        assert!(cells(&lines[0]) <= 5);
    }

    const PRODUCTION: &str =
        "work/customer-identity-provider-production-administrator-credential-password";
    const STAGING: &str =
        "work/customer-identity-provider-staging-administrator-credential-password";

    #[test]
    fn finds_where_a_name_differs_from_its_closest_neighbour() {
        let start = first_difference(PRODUCTION, &[PRODUCTION, STAGING, "bank"]).unwrap();
        assert_eq!(&PRODUCTION[start..start + 10], "production");
        assert_eq!(first_difference("bank", &["bank", "work/github"]), None);
        assert_eq!(first_difference("github", &["github-old"]), None);
        assert_eq!(first_difference("bank", &["bank"]), None);
    }

    #[test]
    fn keeps_the_differing_text_inside_a_long_name() {
        let production = first_difference(PRODUCTION, &[STAGING]).unwrap();
        let staging = first_difference(STAGING, &[PRODUCTION]).unwrap();
        assert_eq!(
            keep_from(PRODUCTION, production, 30),
            "…production-administrator-cre…"
        );
        assert_eq!(
            keep_from(STAGING, staging, 30),
            "…staging-administrator-creden…"
        );
        assert_eq!(
            keep_from(PRODUCTION, production, 60),
            "work/customer-i…production-administrator-credential-password"
        );
        assert_eq!(cells(&keep_from(PRODUCTION, production, 60)), 60);
    }

    #[test]
    fn fits_the_differing_text_into_the_selected_lines() {
        let start = first_difference(STAGING, &[PRODUCTION]);
        let lines = fit_lines(STAGING, start, 23, 32, 2);
        assert_eq!(lines.len(), 2);
        assert!(lines.concat().contains("…staging-administrator"));
        assert!(lines.concat().ends_with("credential-password"));
    }

    #[test]
    fn handles_tiny_widths() {
        assert_eq!(keep_end("bank", 1), "…");
        assert_eq!(keep_end("bank", 0), "");
    }
}
