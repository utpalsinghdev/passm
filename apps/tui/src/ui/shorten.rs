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
    let mut room = width - 1;
    let mut start = text.len();
    for (index, grapheme) in text.grapheme_indices(true).rev() {
        let size = cells(grapheme);
        if size > room {
            break;
        }
        room -= size;
        start = index;
    }
    format!("…{}", &text[start..])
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
    fn handles_tiny_widths() {
        assert_eq!(keep_end("bank", 1), "…");
        assert_eq!(keep_end("bank", 0), "");
    }
}
