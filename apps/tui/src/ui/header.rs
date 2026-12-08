use cursive::theme::Effect;
use cursive::{Printer, Vec2, View};

use super::shorten::{cells, keep_end};

const TITLE: &str = "passm";

pub struct Header {
    path: String,
    status: String,
}

impl Header {
    pub fn new(path: String) -> Self {
        Self {
            path,
            status: String::new(),
        }
    }

    pub fn set_status(&mut self, status: String) {
        self.status = status;
    }
}

impl View for Header {
    fn draw(&self, printer: &Printer) {
        let width = printer.size.x;
        let status_width = cells(&self.status);
        printer.print((width.saturating_sub(status_width), 0), &self.status);
        let room = width.saturating_sub(status_width + 2);
        if room < TITLE.len() {
            return;
        }
        printer.with_effect(Effect::Bold, |printer| printer.print((0, 0), TITLE));
        let path_room = room.saturating_sub(TITLE.len() + 2);
        if path_room > 0 {
            printer.print((TITLE.len() + 2, 0), &keep_end(&self.path, path_room));
        }
    }

    fn required_size(&mut self, constraint: Vec2) -> Vec2 {
        Vec2::new(constraint.x, 1)
    }
}
