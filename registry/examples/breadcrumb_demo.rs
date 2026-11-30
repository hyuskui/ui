use gpui::{div, prelude::*, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::breadcrumb::Breadcrumb;

const TRAIL: [&str; 4] = ["Home", "Docs", "Components", "Breadcrumb"];

#[derive(Default)]
pub struct DocsTrail {
    visited: Option<usize>,
}

impl Render for DocsTrail {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let status = match self.visited.and_then(|ix| TRAIL.get(ix)) {
            Some(page) => format!("Navigate to {page}"),
            None => "Click a link".to_string(),
        };

        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_4()
            .child(
                Breadcrumb::new("trail")
                    .item(TRAIL[0])
                    .ellipsis()
                    .item(TRAIL[2])
                    .item(TRAIL[3])
                    .on_select(cx.listener(|this, ix: &usize, _, cx| {
                        // The ellipsis at index 1 stands in for "Docs".
                        this.visited = Some(*ix);
                        cx.notify();
                    })),
            )
            .child(div().text_xs().text_color(cx.theme().muted_foreground).child(status))
    }
}
