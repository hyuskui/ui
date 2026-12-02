//! Horizontal
//!
//! `horizontal()` scrolls sideways and fades the left and right edges, like `scroll-fade-x`.
//! @order 1

use gpui::{div, prelude::*, px, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::scroll_fade::ScrollFade;

const TAGS: [&str; 12] = [
    "Design",
    "Engineering",
    "Marketing",
    "Product",
    "Research",
    "Sales",
    "Support",
    "Operations",
    "Finance",
    "Legal",
    "People",
    "Security",
];

pub fn scroll_fade_horizontal(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();

    ScrollFade::new("tags")
        .horizontal()
        .scrollbar(false)
        .w(px(320.0))
        .child(div().flex().gap_2().children(TAGS.map(|tag| {
            div()
                .flex_none()
                .px_3()
                .py_1()
                .rounded_full()
                .border_1()
                .border_color(theme.border)
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .child(tag)
        })))
}
