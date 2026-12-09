use cursive::traits::{Nameable, Resizable};
use cursive::view::{View, ViewWrapper};
use cursive::views::{HideableView, LinearLayout, NamedView, Panel, ResizedView, TextView};
use cursive::{wrap_impl, Vec2};

type Pane = HideableView<ResizedView<Panel<NamedView<TextView>>>>;

pub struct Responsive {
    inner: LinearLayout,
}

impl Responsive {
    pub fn new(left: impl View + 'static) -> Self {
        Self {
            inner: LinearLayout::horizontal()
                .child(left.full_width())
                .child(HideableView::new(
                    Panel::new(
                        TextView::new("Select an entry to see its context.").with_name("context"),
                    )
                    .title(" Context ")
                    .fixed_width(34),
                )),
        }
    }

    fn adapt(&mut self, size: Vec2) {
        if let Some(pane) = self
            .inner
            .get_child_mut(1)
            .and_then(|view| view.downcast_mut::<Pane>())
        {
            pane.set_visible(size.x >= 100);
        }
    }
}

impl ViewWrapper for Responsive {
    wrap_impl!(self.inner: LinearLayout);

    fn wrap_required_size(&mut self, size: Vec2) -> Vec2 {
        self.adapt(size);
        self.inner.required_size(size)
    }

    fn wrap_layout(&mut self, size: Vec2) {
        self.adapt(size);
        self.inner.layout(size);
    }
}
