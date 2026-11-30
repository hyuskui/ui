use gpui::{div, prelude::*, AnyElement, App, Window};

/// Keeps its content at a fixed width-to-height ratio, e.g. `AspectRatio::new(16.0 / 9.0)`.
/// It fills the width of its parent and derives its height from that.
#[derive(IntoElement)]
pub struct AspectRatio {
    ratio: f32,
    children: Vec<AnyElement>,
}

impl AspectRatio {
    pub fn new(ratio: f32) -> Self {
        Self {
            ratio,
            children: Vec::new(),
        }
    }
}

impl ParentElement for AspectRatio {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AspectRatio {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        // A non-positive or NaN ratio would collapse or blow up the layout, so fall back to square.
        let ratio = if self.ratio.is_finite() && self.ratio > 0.0 { self.ratio } else { 1.0 };
        div()
            .relative()
            .w_full()
            .aspect_ratio(ratio)
            .overflow_hidden()
            .child(div().absolute().inset_0().children(self.children))
    }
}
