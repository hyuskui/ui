//! Play Once
//!
//! `once()` sweeps a single time, like `shimmer-once`, e.g. to mark a finished response. Give
//! it a new id, such as `("done", replays)`, to sweep again.
//! @order 5

use std::time::Duration;

use gpui::{prelude::*, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::shimmer::Shimmer;

pub fn shimmer_once(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    Shimmer::new("done", "Response generated.")
        .duration(Duration::from_millis(1100))
        .once()
        .text_sm()
        .text_color(cx.theme().muted_foreground)
}
