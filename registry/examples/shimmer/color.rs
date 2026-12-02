//! Color
//!
//! `color()` tints the band instead of fading the text, like `shimmer-color-<color>`. The
//! color's alpha is the tint's strength at the band's center.
//! @order 1

use gpui::{div, prelude::*, rgb, App, Hsla, Window};

use crate::theme::ActiveTheme;
use crate::ui::shimmer::Shimmer;

pub fn shimmer_color(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;
    // Tailwind's blue-500 at 60%, like `shimmer-color-blue-500/60`, and `#378ADD`.
    let blue = Hsla::from(rgb(0x3b82f6)).opacity(0.6);
    let custom = Hsla::from(rgb(0x378add));

    div()
        .flex()
        .flex_col()
        .gap_4()
        .text_sm()
        .text_color(muted)
        .child(Shimmer::new("blue", "Generating response…").color(blue))
        .child(Shimmer::new("custom", "Generating response…").color(custom))
}
