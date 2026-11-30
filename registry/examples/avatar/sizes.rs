//! Sizes
//!
//! `AvatarSize::Sm` is 24px, `Default` 32px and `Lg` 40px. Pass pixels for anything else.
//! @order 4

use gpui::{div, prelude::*, px};

use crate::ui::avatar::{Avatar, AvatarSize};

pub fn avatar_sizes() -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_4()
        .child(Avatar::new("SM").size(AvatarSize::Sm))
        .child(Avatar::new("MD"))
        .child(Avatar::new("LG").size(AvatarSize::Lg))
        .child(Avatar::new("XL").size(px(56.0)))
}
