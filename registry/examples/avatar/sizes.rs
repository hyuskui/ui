//! Sizes
//!
//! `AvatarSize::Sm` is 24px, `Default` 32px and `Lg` 40px. Pass pixels for anything else.
//! @order 7

use gpui::{div, prelude::*};

use crate::ui::avatar::{Avatar, AvatarSize};

pub fn avatar_sizes() -> impl IntoElement {
    let shadcn = |size: AvatarSize| {
        Avatar::new("CN")
            .src("https://avatars.githubusercontent.com/u/124599?v=4")
            .size(size)
            .grayscale(true)
    };
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .child(shadcn(AvatarSize::Sm))
        .child(shadcn(AvatarSize::Default))
        .child(shadcn(AvatarSize::Lg))
}
