//! Avatar Group with Icon
//!
//! `count_icon` puts an icon in the bubble instead of a number, such as a plus to add people.
//! @order 6

use gpui::prelude::*;

use crate::icons::PLUS;
use crate::ui::avatar::{Avatar, AvatarGroup};

pub fn avatar_group_count_icon() -> impl IntoElement {
    AvatarGroup::new()
        .child(Avatar::new("CN").src("https://avatars.githubusercontent.com/u/124599?v=4").grayscale(true))
        .child(Avatar::new("LR").src("https://avatars.githubusercontent.com/u/8675906?v=4").grayscale(true))
        .child(Avatar::new("ER").src("https://avatars.githubusercontent.com/u/6880091?v=4").grayscale(true))
        .count_icon(PLUS)
}
