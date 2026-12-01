//! Shimmer
//!
//! `shimmer` sweeps a light band across the label while something is still streaming.
//! @order 3
//! @height 248

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::marker::{Marker, MarkerVariant};

pub fn marker_shimmer(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    div()
        .w(px(384.0))
        .flex()
        .flex_col()
        .gap(px(32.0))
        .py_12()
        .child(Marker::new("thinking").shimmer(true).label("Thinking..."))
        .child(Marker::new("reading").variant(MarkerVariant::Separator).shimmer(true).label("Reading 4 files"))
}
