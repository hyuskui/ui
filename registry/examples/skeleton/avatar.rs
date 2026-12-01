//! Avatar
//!
//! A round skeleton with two short lines, sized like an avatar beside a name and handle.
//! @order 1

use gpui::{div, prelude::*, px};

use crate::ui::skeleton::Skeleton;

pub fn skeleton_avatar() -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_4()
        .child(Skeleton::new("avatar-image").size(px(40.0)).rounded_full())
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(Skeleton::new("avatar-name").w(px(150.0)).h(px(16.0)))
                .child(Skeleton::new("avatar-handle").w(px(100.0)).h(px(16.0))),
        )
}
