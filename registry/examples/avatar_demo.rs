use gpui::{div, prelude::*, rgb};

use crate::ui::avatar::{Avatar, AvatarGroup, AvatarSize};

pub fn avatar_demo() -> impl IntoElement {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_12()
        // Basic, and with an "online" badge.
        .child(Avatar::new("HK"))
        .child(Avatar::new("ZD").badge_color(rgb(0x16a34a)))
        // A group with a count of the people not shown.
        .child(
            AvatarGroup::new()
                .child(Avatar::new("HK"))
                .child(Avatar::new("ZD"))
                .child(Avatar::new("FR"))
                .count(3),
        )
        // Sizes.
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(Avatar::new("SM").size(AvatarSize::Sm))
                .child(Avatar::new("MD"))
                .child(Avatar::new("LG").size(AvatarSize::Lg)),
        )
}
