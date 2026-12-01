//! Separator
//!
//! `MarkerVariant::Separator` centers the label between two lines, e.g. for a date or a break in the conversation.
//! @order 4
//! @height 300

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::marker::{Marker, MarkerVariant};

pub fn marker_separator(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    div()
        .w(px(384.0))
        .flex()
        .flex_col()
        .gap(px(32.0))
        .py_12()
        .child(Marker::new("today").variant(MarkerVariant::Separator).label("Today"))
        .child(Marker::new("worked").variant(MarkerVariant::Separator).label("Worked for 42s"))
        .child(Marker::new("compacted").variant(MarkerVariant::Separator).label("Conversation compacted"))
}
