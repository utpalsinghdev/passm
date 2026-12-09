use cursive::view::{View, ViewWrapper};
use cursive::views::{NamedView, ScrollView, SelectView};
use cursive::{wrap_impl, Vec2};

use super::text::keep_end;

const SCROLLBAR_WIDTH: usize = 2;

fn folder_color(name: &str) -> cursive::theme::Color {
    use cursive::theme::{BaseColor, Color};
    let colors = [
        BaseColor::Cyan,
        BaseColor::Green,
        BaseColor::Yellow,
        BaseColor::Magenta,
        BaseColor::Blue,
    ];
    let hash = name
        .split('/')
        .next()
        .unwrap_or(name)
        .bytes()
        .fold(0usize, |hash, byte| {
            hash.wrapping_mul(31).wrapping_add(usize::from(byte))
        });
    Color::Light(colors[hash % colors.len()])
}

type Inner = ScrollView<NamedView<SelectView<String>>>;

pub struct EntryList {
    scroll: Inner,
    badges: std::collections::HashMap<String, &'static str>,
}

impl EntryList {
    pub fn new(list: NamedView<SelectView<String>>) -> Self {
        Self {
            scroll: ScrollView::new(list),
            badges: Default::default(),
        }
    }

    pub fn set_badges(&mut self, badges: std::collections::HashMap<String, &'static str>) {
        self.badges = badges;
    }

    pub fn scroll_to_top(&mut self) {
        self.scroll.scroll_to_top();
    }
}

impl ViewWrapper for EntryList {
    wrap_impl!(self.scroll: Inner);

    fn wrap_layout(&mut self, size: Vec2) {
        let width = size.x.saturating_sub(SCROLLBAR_WIDTH);
        let mut list = self.scroll.get_inner_mut().get_mut();
        for (label, name) in list.iter_mut() {
            let badge = self.badges.get(name).copied().unwrap_or("[pass]");
            let mut styled = cursive::utils::markup::StyledString::styled(
                format!("{badge} "),
                cursive::theme::Color::Dark(cursive::theme::BaseColor::Cyan),
            );
            let visible = keep_end(name, width.saturating_sub(badge.len() + 1));
            if let Some((folder, leaf)) = visible.rsplit_once('/') {
                styled.append_styled(format!("{folder}/"), folder_color(name));
                styled.append_plain(leaf);
            } else {
                styled.append_plain(visible);
            }
            *label = styled;
        }
        drop(list);
        self.scroll.layout(size);
    }
}
