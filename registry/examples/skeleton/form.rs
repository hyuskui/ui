//! Form
//!
//! Short label bars over input-height blocks, then a button-sized block, while a form loads.
//! @order 4

use gpui::{div, prelude::*, px};

use crate::ui::skeleton::Skeleton;

pub fn skeleton_form() -> impl IntoElement {
    let field = |id: &'static str, label_width: f32| {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(Skeleton::new((id, 0usize)).w(px(label_width)).h(px(16.0)))
            .child(Skeleton::new((id, 1usize)).w_full().h(px(32.0)))
    };
    div()
        .w(px(320.0))
        .flex()
        .flex_col()
        .gap(px(28.0))
        .child(field("form-name", 80.0))
        .child(field("form-email", 96.0))
        .child(Skeleton::new("form-submit").w(px(96.0)).h(px(32.0)))
}
