//! Table
//!
//! One row of skeleton cells per table row while the data loads. Each skeleton gets its own id
//! from the row index.
//! @order 5

use gpui::{div, prelude::*, px};

use crate::ui::skeleton::Skeleton;

pub fn skeleton_table() -> impl IntoElement {
    div()
        .w(px(400.0))
        .flex()
        .flex_col()
        .gap_4()
        .children((0..5usize).map(|row| {
            div()
                .flex()
                .gap_4()
                .child(Skeleton::new(("table-name", row)).flex_1().h(px(16.0)))
                .child(Skeleton::new(("table-email", row)).w(px(96.0)).h(px(16.0)))
                .child(Skeleton::new(("table-amount", row)).w(px(80.0)).h(px(16.0)))
        }))
}
