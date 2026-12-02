//! No Overflow
//!
//! Content that fits doesn't fade: the edges only fade toward content you can scroll to.
//! @order 4

use gpui::{div, prelude::*, px, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::scroll_fade::ScrollFade;

pub fn scroll_fade_no_overflow(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let border = cx.theme().border;

    ScrollFade::new("short")
        .w(px(320.0))
        .h(px(192.0))
        .rounded(px(16.0))
        .border_1()
        .border_color(border)
        .child(div().flex().flex_col().text_sm().children((1..=3).map(|n| {
            div()
                .px_4()
                .py_3()
                .border_b_1()
                .border_color(border)
                .child(format!("Item {n}"))
        })))
}
