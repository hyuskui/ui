//! Avatar Group Count
//!
//! `count` ends the group with a "+N" bubble for the people not shown.
//! @order 3

use gpui::prelude::*;

use crate::ui::avatar::{Avatar, AvatarGroup, AvatarSize};

pub fn avatar_group_count() -> impl IntoElement {
    AvatarGroup::new()
        .size(AvatarSize::Lg)
        .child(Avatar::new("HK").size(AvatarSize::Lg))
        .child(Avatar::new("ZD").size(AvatarSize::Lg))
        .child(Avatar::new("FR").size(AvatarSize::Lg))
        .count(3)
}
