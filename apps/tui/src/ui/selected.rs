use cursive::theme::Effect;
use cursive::{Printer, Vec2, View};

use super::shorten::fit_lines;

const LABEL: &str = "Selected ";
const MAX_LINES: usize = 2;

pub struct SelectedName {
    name: Option<String>,
    focus: Option<usize>,
}

impl SelectedName {
    pub fn new() -> Self {
        Self {
            name: None,
            focus: None,
        }
    }

    pub fn set(&mut self, name: Option<String>, focus: Option<usize>) {
        self.name = name;
        self.focus = focus;
    }

    fn lines(&self, width: usize) -> Vec<String> {
        self.name.as_deref().map_or_else(Vec::new, |name| {
            fit_lines(
                name,
                self.focus,
                width.saturating_sub(LABEL.len()),
                width,
                MAX_LINES,
            )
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
