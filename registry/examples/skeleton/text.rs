//! Text
//!
//! Full-width lines with a shorter last line stand in for a paragraph.
//! @order 3

use gpui::{div, prelude::*, px, relative};

use crate::ui::skeleton::Skeleton;

pub fn skeleton_text() -> impl IntoElement {
    div()
        .w(px(320.0))
        .flex()
        .flex_col()
        .gap_2()
        .child(Skeleton::new("text-1").w_full().h(px(16.0)))
        .child(Skeleton::new("text-2").w_full().h(px(16.0)))
        .child(Skeleton::new("text-3").w(relative(0.75)).h(px(16.0)))
}
