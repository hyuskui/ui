//! Duration
//!
//! `duration()` sets one sweep's length, like `shimmer-duration-<ms>`. The default is 2s.
//! @order 2

use std::time::Duration;

use gpui::{div, prelude::*, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::shimmer::Shimmer;

pub fn shimmer_duration(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_4()
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .child(Shimmer::new("default", "Generating response…"))
        .child(Shimmer::new("fast", "Generating response…").duration(Duration::from_millis(1000)))
}
