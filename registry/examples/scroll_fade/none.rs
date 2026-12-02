//! Disabling the Fade
//!
//! `enabled(false)` keeps the edges crisp, like `scroll-fade-none`, e.g. on a wide layout.
//! @order 5

use gpui::{div, prelude::*, px, App, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::scroll_fade::ScrollFade;

pub fn scroll_fade_none(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let (border, muted) = (theme.border, theme.muted_foreground);
    let list = |id: &'static str, enabled: bool, label: &'static str| {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().text_xs().text_color(muted).child(SharedString::from(label)))
            .child(
                ScrollFade::new(id)
                    .enabled(enabled)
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
        .child(list("faded", true, "ScrollFade"))
        .child(list("crisp", false, "enabled(false)"))
}
