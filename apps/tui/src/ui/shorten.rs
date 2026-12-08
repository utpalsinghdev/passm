pub fn keep_end(text: &str, width: usize) -> String {
    let length = text.chars().count();
    if length <= width {
        return text.to_string();
    }
    if width == 0 {
        return String::new();
    }
    let tail: String = text.chars().skip(length - (width - 1)).collect();
    format!("…{tail}")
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
        assert_eq!(eu.chars().count(), 20);
    }

    #[test]
    fn handles_tiny_widths() {
        assert_eq!(keep_end("bank", 1), "…");
        assert_eq!(keep_end("bank", 0), "");
    }
}
