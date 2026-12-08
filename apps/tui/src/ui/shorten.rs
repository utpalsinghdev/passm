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

pub fn fit_lines(text: &str, first_room: usize, width: usize, max_lines: usize) -> Vec<String> {
    let mut budget = first_room + width * max_lines.saturating_sub(1);
    loop {
        let lines = wrap(&keep_middle(text, budget), first_room, width);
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
        let lines = fit_lines(&name, 7, 16, 2);
        assert_eq!(lines.len(), 2);
        assert!(cells(&lines[0]) <= 7 && cells(&lines[1]) <= 16);
        assert!(lines[0].starts_with("depart") && lines[1].ends_with("admin-eu"));
        assert!(lines[1].contains('…'));
        assert_eq!(fit_lines("bank", 7, 16, 2), vec!["bank"]);
        assert_eq!(fit_lines("work/github", 7, 16, 2), vec!["work/gi", "thub"]);
    }

    #[test]
    fn wraps_wide_characters_without_overflowing_a_line() {
        let lines = fit_lines(&"系".repeat(20), 5, 6, 3);
        assert_eq!(lines.len(), 3);
        assert!(lines.iter().all(|line| cells(line) <= 6));
        assert!(cells(&lines[0]) <= 5);
    }

    #[test]
    fn handles_tiny_widths() {
        assert_eq!(keep_end("bank", 1), "…");
        assert_eq!(keep_end("bank", 0), "");
    }
}
