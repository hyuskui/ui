//! Avatar Group Count
//!
//! `count` ends the group with a "+N" bubble for the people not shown.
//! @order 5

use gpui::prelude::*;

use crate::ui::avatar::{Avatar, AvatarGroup};

pub fn avatar_group_count() -> impl IntoElement {
    AvatarGroup::new()
        .child(Avatar::new("CN").src("https://avatars.githubusercontent.com/u/124599?v=4").grayscale(true))
        .child(Avatar::new("LR").src("https://avatars.githubusercontent.com/u/8675906?v=4").grayscale(true))
        .child(Avatar::new("ER").src("https://avatars.githubusercontent.com/u/6880091?v=4").grayscale(true))
        .count(3)
}
