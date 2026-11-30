//! Vertical
//!
//! `Separator::vertical()` fills its parent's height, so give the row a fixed height.
//! @order 1

use gpui::{div, prelude::*, px};

use crate::ui::separator::Separator;

pub fn separator_vertical() -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .h(px(20.0))
        .gap_4()
        .text_sm()
        .child("Blog")
        .child(Separator::vertical())
        .child("Docs")
        .child(Separator::vertical())
        .child("Source")
}
