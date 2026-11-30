//! Portrait
//!
//! `AspectRatio::new(9.0 / 16.0)` frames tall content such as phone screenshots and stories.
//! @order 2

use gpui::{div, linear_color_stop, linear_gradient, prelude::*, px, rgb, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::aspect_ratio::AspectRatio;

pub fn aspect_ratio_portrait(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let radius = cx.theme().radius;
    div().w(px(160.0)).child(
        AspectRatio::new(9.0 / 16.0).child(
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .rounded(radius)
                .bg(linear_gradient(
                    180.0,
                    linear_color_stop(rgb(0xf97316), 0.0),
                    linear_color_stop(rgb(0xdb2777), 1.0),
                ))
                .text_2xl()
                .text_color(rgb(0xffffff))
                .child("9 : 16"),
        ),
    )
}
