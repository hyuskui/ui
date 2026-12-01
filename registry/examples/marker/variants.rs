//! Variants
//!
//! `Default` for inline notes, `Separator` for a centered label between lines, and `Border` for a row with a line under it.
//! @order 1
//! @height 309

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::marker::{Marker, MarkerVariant};

pub fn marker_variants(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    div()
        .w(px(384.0))
        .flex()
        .flex_col()
        .gap(px(32.0))
        .py_12()
        .child(Marker::new("default").label("A default marker for inline notes."))
        .child(Marker::new("separator").variant(MarkerVariant::Separator).label("A separator marker"))
        .child(Marker::new("border").variant(MarkerVariant::Border).label("A border marker for row boundaries."))
}
