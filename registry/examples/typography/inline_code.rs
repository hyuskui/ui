//! Inline code
//!
//! `Typography::inline_code` is a monospace span on a muted fill. Place it beside other text in a
//! flex row.
//! @order 9

use gpui::{div, prelude::*};

use crate::ui::typography::Typography;

pub fn typography_inline_code() -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(Typography::p("Install it with"))
        .child(Typography::inline_code("cargo hyuskui add typography"))
}
