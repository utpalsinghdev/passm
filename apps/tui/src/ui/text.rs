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

pub fn wrap(text: &str, first_room: usize, width: usize) -> Vec<String> {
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
    fn drops_the_start_so_the_end_stays_visible() {
        let eu = keep_end("accounts/finance/production/identity-provider/admin-eu", 20);
        assert_eq!(eu, "…y-provider/admin-eu");
        assert_eq!(cells(&eu), 20);
    }

    #[test]
    fn counts_terminal_cells_for_wide_characters() {
        let folder = "系統".repeat(12);
        let readonly = keep_end(&format!("{folder}/repository-readonly"), 30);
        assert_eq!(readonly, "…系統系統/repository-readonly");
        assert!(cells(&readonly) <= 30);
    }

    #[test]
    fn never_splits_a_grapheme() {
        assert_eq!(keep_end("xae\u{301}b", 3), "…e\u{301}b");
        assert_eq!(keep_end("日本", 2), "…");
    }

    #[test]
    fn handles_tiny_widths() {
        assert_eq!(keep_end("bank", 1), "…");
        assert_eq!(keep_end("bank", 0), "");
    }

    #[test]
    fn wraps_text_without_dropping_any_of_it() {
        assert_eq!(wrap("bank", 7, 16), vec!["bank"]);
        assert_eq!(wrap("work/github", 7, 16), vec!["work/gi", "thub"]);
        let lines = wrap(&"系".repeat(20), 5, 6);
        assert_eq!(lines.concat(), "系".repeat(20));
        assert!(cells(&lines[0]) <= 5);
        assert!(lines.iter().all(|line| cells(line) <= 6));
    }
}
