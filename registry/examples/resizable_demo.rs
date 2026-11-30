use gpui::{div, prelude::*, px, Axis, Context, FontWeight, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::resizable::ResizablePanelGroup;

pub struct Workspace {
    columns: Vec<f32>,
    rows: Vec<f32>,
}

impl Default for Workspace {
    fn default() -> Self {
        Self { columns: vec![50.0, 50.0], rows: vec![25.0, 75.0] }
    }
}

fn pane(label: impl Into<SharedString>) -> impl IntoElement {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .p_6()
        .font_weight(FontWeight::SEMIBOLD)
        .child(label.into())
}

impl Render for Workspace {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let border = cx.theme().border;

        let stacked = ResizablePanelGroup::new("rows", Axis::Vertical)
            .sizes(self.rows.clone())
            .on_resize(cx.listener(|this, sizes: &Vec<f32>, _, cx| {
                this.rows = sizes.clone();
                cx.notify();
            }))
            .panel(pane("Two"))
            .panel(pane("Three"));

        div()
            .w(px(448.0))
            .h(px(200.0))
            .rounded(px(10.0))
            .border_1()
            .border_color(border)
            .overflow_hidden()
            .child(
                ResizablePanelGroup::new("columns", Axis::Horizontal)
                    .sizes(self.columns.clone())
                    .with_handle(true)
                    .on_resize(cx.listener(|this, sizes: &Vec<f32>, _, cx| {
                        this.columns = sizes.clone();
                        cx.notify();
                    }))
                    .panel(pane("One"))
                    .panel(stacked),
            )
    }
}
