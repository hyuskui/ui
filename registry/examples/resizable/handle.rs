//! Handle
//!
//! `with_handle` shows a grip on the divider, a hint that it can be dragged.
//! @order 2

use gpui::{div, prelude::*, px, Axis, Context, FontWeight, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::resizable::ResizablePanelGroup;

pub struct ResizableHandle {
    sizes: Vec<f32>,
}

impl Default for ResizableHandle {
    fn default() -> Self {
        Self { sizes: vec![25.0, 75.0] }
    }
}

/// A panel's label, centered, in the docs' 15px body text.
fn pane(label: impl Into<SharedString>) -> impl IntoElement {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .p_6()
        .text_size(px(15.0))
        .line_height(px(26.25))
        .font_weight(FontWeight::SEMIBOLD)
        .child(label.into())
}

impl Render for ResizableHandle {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .w(px(384.0))
            .h(px(208.0))
            .rounded(theme.radius)
            .border_1()
            .border_color(theme.border)
            .overflow_hidden()
            .child(
                ResizablePanelGroup::new("resizable-handle", Axis::Horizontal)
                    .sizes(self.sizes.clone())
                    .with_handle(true)
                    .on_resize(cx.listener(|this, sizes: &Vec<f32>, _, cx| {
                        this.sizes = sizes.clone();
                        cx.notify();
                    }))
                    .panel(pane("Sidebar"))
                    .panel(pane("Content")),
            )
    }
}
