use cursive::{Printer, Vec2, View};

use super::shorten::cells;

const SEPARATOR: &str = "   ";

pub struct Hints {
    hints: &'static [&'static str],
}

impl Hints {
    pub fn new(hints: &'static [&'static str]) -> Self {
        Self { hints }
    }
}

impl View for Hints {
    fn draw(&self, printer: &Printer) {
        for (row, line) in pack(self.hints, printer.size.x).iter().enumerate() {
            printer.print((0, row), line);
        }
    }

    fn required_size(&mut self, constraint: Vec2) -> Vec2 {
        Vec2::new(constraint.x, pack(self.hints, constraint.x).len())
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
