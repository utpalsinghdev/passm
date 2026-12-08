use cursive::theme::Effect;
use cursive::{Printer, Vec2, View};

use super::text::wrap;

const LABEL: &str = "Selected ";

pub struct SelectedName {
    name: Option<String>,
}

impl SelectedName {
    pub fn new() -> Self {
        Self { name: None }
    }

    pub fn set(&mut self, name: Option<String>) {
        self.name = name;
    }

    fn lines(&self, width: usize) -> Vec<String> {
        self.name.as_deref().map_or_else(Vec::new, |name| {
            wrap(name, width.saturating_sub(LABEL.len()), width)
        })
    }
}

impl View for SelectedName {
    fn draw(&self, printer: &Printer) {
        let lines = self.lines(printer.size.x);
        if lines.is_empty() {
            return;
        }
        printer.with_effect(Effect::Bold, |printer| printer.print((0, 0), LABEL));
        for (row, line) in lines.iter().enumerate() {
            let column = if row == 0 { LABEL.len() } else { 0 };
            printer.print((column, row), line);
        }
    }

    fn required_size(&mut self, constraint: Vec2) -> Vec2 {
        Vec2::new(constraint.x, self.lines(constraint.x).len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::text::cells;

    fn shown(name: &str, width: usize) -> Vec<String> {
        let mut view = SelectedName::new();
        view.set(Some(name.to_string()));
        view.lines(width)
    }

    #[test]
    fn holds_the_full_name_of_long_and_colliding_entries() {
        let names = [
            "work/customer-identity-provider-production-backup-administrator-credential-password",
            "work/customer-identity-provider-staging-backup-administrator-credential-password",
            "work/customer-identity-provider-production-primary-administrator-credential-password",
            "work/customer-identity-provider-staging-primary-administrator-credential-password",
            "production-customer-identity-provider-administrator-credential-password",
            "staging-customer-identity-provider-administrator-credential-password",
            &format!("a{}", "x".repeat(70)),
            &format!("b{}", "x".repeat(70)),
            &format!("work/a{}", "x".repeat(70)),
            &format!("work/ba{}", "x".repeat(70)),
            &format!("{}/admin-eu", "賬戶".repeat(30)),
        ];
        for width in [32, 80] {
            let mut seen = Vec::new();
            for name in names {
                let lines = shown(name, width);
                assert_eq!(lines.concat(), name);
                assert!(cells(&lines[0]) <= width - LABEL.len());
                assert!(lines.iter().all(|line| cells(line) <= width));
                assert!(!seen.contains(&lines));
                seen.push(lines);
            }
        }
    }

    #[test]
    fn shows_nothing_without_a_selection() {
        assert!(SelectedName::new().lines(32).is_empty());
    }
}
