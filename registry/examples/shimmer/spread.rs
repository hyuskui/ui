//! Spread
//!
//! `spread()` sets how far the band reaches to each side of its center, like
//! `shimmer-spread-<n>`. The default is `3ch + 40px`.
//! @order 3

use gpui::{div, prelude::*, px, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::shimmer::Shimmer;

pub fn shimmer_spread(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_4()
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        // `shimmer-spread-4`, `shimmer-spread-24` and `shimmer-spread-[5rem]`.
        .child(Shimmer::new("narrow", "Generating response…").spread(px(16.0)))
        .child(Shimmer::new("wide", "Generating response…").spread(px(96.0)))
        .child(Shimmer::new("rem", "Generating response…").spread(px(80.0)))
}
