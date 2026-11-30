use gpui::{div, prelude::*, px};

use crate::ui::skeleton::Skeleton;

pub fn skeleton_demo() -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_4()
        .child(Skeleton::new("avatar").size(px(48.0)).rounded_full())
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(Skeleton::new("title").w(px(250.0)).h(px(16.0)))
                .child(Skeleton::new("subtitle").w(px(200.0)).h(px(16.0))),
        )
}
