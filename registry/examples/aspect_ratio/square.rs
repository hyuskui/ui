//! Square
//!
//! `AspectRatio::new(1.0)` keeps content square, the usual frame for thumbnails and avatars.
//! @order 1

use gpui::{div, linear_color_stop, linear_gradient, prelude::*, px, rgb, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::aspect_ratio::AspectRatio;

pub fn aspect_ratio_square(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let radius = cx.theme().radius;
    div().w(px(240.0)).child(
        AspectRatio::new(1.0).child(
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .rounded(radius)
                .bg(linear_gradient(
                    135.0,
                    linear_color_stop(rgb(0x0ea5e9), 0.0),
                    linear_color_stop(rgb(0x6366f1), 1.0),
                ))
                .text_2xl()
                .text_color(rgb(0xffffff))
                .child("1 : 1"),
        ),
    )
}
