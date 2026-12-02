//! Disabling the Shimmer
//!
//! `enabled(false)` shows the text without the sweep, like `shimmer-none`, e.g. once a
//! response has finished streaming. Reduced motion turns it off too.
//! @order 6

use gpui::{div, prelude::*, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::shimmer::Shimmer;

pub fn shimmer_none(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_4()
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .child(Shimmer::new("on", "Generating response…"))
        .child(Shimmer::new("off", "Generating response…").enabled(false))
}
