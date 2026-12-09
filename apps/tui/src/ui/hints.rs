use cursive::{Printer, Vec2, View};

use super::text::cells;

const SEPARATOR: &str = "   ";

pub struct Hints {
    hints: Vec<&'static str>,
}

impl Hints {
    pub fn set(&mut self, hints: &'static [&'static str]) {
        self.hints = hints.to_vec();
    }

    pub fn set_primary(&mut self, hint: &'static str) {
        if let Some(first) = self.hints.first_mut() {
            *first = hint;
        }
    }

    pub fn new(hints: &'static [&'static str]) -> Self {
        Self {
            hints: hints.to_vec(),
        }
    }
}

impl View for Hints {
    fn draw(&self, printer: &Printer) {
        for (row, line) in pack(&self.hints, printer.size.x).iter().enumerate() {
            printer.print((0, row), line);
        }
    }

    fn required_size(&mut self, constraint: Vec2) -> Vec2 {
        Vec2::new(constraint.x, pack(&self.hints, constraint.x).len())
    }
}

fn pack(hints: &[&str], width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for hint in hints {
        match lines.last_mut() {
            Some(line) if cells(line) + SEPARATOR.len() + cells(hint) <= width => {
                line.push_str(SEPARATOR);
                line.push_str(hint);
            }
            _ => lines.push(hint.to_string()),
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    const HINTS: &[&str] = &["Enter copy", "Esc quit", "↑/↓ move", "Ctrl+S sort"];

    #[test]
    fn keeps_hints_on_one_line_when_they_fit() {
        assert_eq!(
            pack(HINTS, 80),
            vec!["Enter copy   Esc quit   ↑/↓ move   Ctrl+S sort"]
        );
    }

    #[test]
    fn wraps_only_between_hints() {
        assert_eq!(
            pack(HINTS, 24),
            vec!["Enter copy   Esc quit", "↑/↓ move   Ctrl+S sort"]
        );
    }
}
