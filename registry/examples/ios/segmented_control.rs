//! Segmented Control
//!
//! Day, Week and Month for a calendar; the pill slides to the tapped segment.
//! @order 11

use gpui::{div, prelude::*, px, Context, FontWeight, Window};

use crate::ios::kit::{safe_area, text};
use crate::ios::segmented_control::SegmentedControl;
use crate::theme::ActiveTheme;

#[derive(Default)]
pub struct Range {
    selected: usize,
}

const RANGES: [(&str, &str); 3] = [
    ("Day", "3 events today"),
    ("Week", "11 events this week"),
    ("Month", "38 events in December"),
];

impl Render for Range {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let safe = safe_area(window, cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(20.0))
            .pt(safe.top + px(16.0))
            .px(px(16.0))
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                RANGES
                    .iter()
                    .fold(SegmentedControl::new("range"), |control, (label, _)| control.segment(*label))
                    .selected(self.selected)
                    .on_select(cx.listener(|this, ix: &usize, _, cx| {
                        this.selected = *ix;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .text_size(px(text::TITLE3))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(RANGES[self.selected].1),
            )
    }
}
