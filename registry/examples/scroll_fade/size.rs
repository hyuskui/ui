//! Fade Size
//!
//! `fade_size()` sets how deep the edges fade, like `scroll-fade-4` and `scroll-fade-24`.
//! `edge_size()` sets one edge, and `relative(0.15)` gives a share of the region.
//! @order 3

use gpui::{div, prelude::*, px, App, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::scroll_fade::ScrollFade;

pub fn scroll_fade_size(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let (border, muted) = (theme.border, theme.muted_foreground);
    let list = |id: &'static str, size: f32, label: &'static str| {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().text_xs().text_color(muted).child(SharedString::from(label)))
            .child(
                ScrollFade::new(id)
                    .fade_size(px(size))
                    .w(px(176.0))
                    .h(px(192.0))
                    .rounded(px(12.0))
                    .border_1()
                    .border_color(border)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .p_1()
                            .text_sm()
                            .children((1..=8).map(|n| div().px_3().py_2().child(format!("Item {n}")))),
                    ),
            )
    };

    div()
        .flex()
        .gap_4()
        .child(list("small", 16.0, "fade_size(px(16.0))"))
        .child(list("large", 96.0, "fade_size(px(96.0))"))
}
