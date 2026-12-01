use gpui::{div, prelude::*, px, Axis, Context, FontWeight, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::resizable::ResizablePanelGroup;

pub struct ResizableDemo {
    columns: Vec<f32>,
    rows: Vec<f32>,
}

impl Default for ResizableDemo {
    fn default() -> Self {
        Self { columns: vec![50.0, 50.0], rows: vec![25.0, 75.0] }
    }
}

/// A panel's label, centered, in the docs' 15px body text.
fn pane(label: impl Into<SharedString>) -> gpui::Div {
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

impl Render for ResizableDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        let stacked = ResizablePanelGroup::new("resizable-demo-rows", Axis::Vertical)
            .sizes(self.rows.clone())
            .with_handle(true)
            .on_resize(cx.listener(|this, sizes: &Vec<f32>, _, cx| {
                this.rows = sizes.clone();
                cx.notify();
            }))
            .panel(pane("Two"))
            .panel(pane("Three"));

        div()
            .w(px(384.0))
            .h(px(240.0))
            .rounded(theme.radius)
            .border_1()
            .border_color(theme.border)
            .overflow_hidden()
            .child(
                ResizablePanelGroup::new("resizable-demo-columns", Axis::Horizontal)
                    .sizes(self.columns.clone())
                    .with_handle(true)
                    .on_resize(cx.listener(|this, sizes: &Vec<f32>, _, cx| {
                        this.columns = sizes.clone();
                        cx.notify();
                    }))
                    // shadcn gives this panel's content `h-[200px]`, so it sits at the top of a
                    // panel stretched by the stacked group beside it.
                    .panel(div().size_full().child(pane("One").h(px(200.0))))
                    .panel(stacked),
            )
    }
}
