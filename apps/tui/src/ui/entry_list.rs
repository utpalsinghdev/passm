use cursive::view::{View, ViewWrapper};
use cursive::views::{NamedView, ScrollView, SelectView};
use cursive::{wrap_impl, Vec2};

use super::shorten::keep_end;

const SCROLLBAR_WIDTH: usize = 2;

type Inner = ScrollView<NamedView<SelectView<String>>>;

pub struct EntryList {
    scroll: Inner,
}

impl EntryList {
    pub fn new(list: NamedView<SelectView<String>>) -> Self {
        Self {
            scroll: ScrollView::new(list),
        }
    }

    pub fn scroll_to_top(&mut self) {
        self.scroll.scroll_to_top();
    }
}

impl ViewWrapper for EntryList {
    wrap_impl!(self.scroll: Inner);

    fn wrap_layout(&mut self, size: Vec2) {
        let width = size.x.saturating_sub(SCROLLBAR_WIDTH);
        for (label, name) in self.scroll.get_inner_mut().get_mut().iter_mut() {
            *label = keep_end(name, width).into();
        }
        self.scroll.layout(size);
    }
}
