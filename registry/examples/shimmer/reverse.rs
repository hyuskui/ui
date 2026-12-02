//! Reverse
//!
//! `reverse()` sweeps right to left, like `shimmer-reverse`.
//! @order 4

use gpui::{prelude::*, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::shimmer::Shimmer;

pub fn shimmer_reverse(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    Shimmer::new("reverse", "Generating response…")
        .reverse()
        .text_sm()
        .text_color(cx.theme().muted_foreground)
}
