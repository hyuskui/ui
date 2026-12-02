use gpui::{prelude::*, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::shimmer::Shimmer;

pub fn shimmer_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    Shimmer::new("generating", "Generating response…")
        .text_sm()
        .text_color(cx.theme().muted_foreground)
}
