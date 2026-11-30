//! Avatar Group
//!
//! `AvatarGroup` overlaps its avatars and rings each in the background color so the faces stay
//! distinct.
//! @order 2

use gpui::prelude::*;

use crate::ui::avatar::{Avatar, AvatarGroup};

pub fn avatar_group() -> impl IntoElement {
    AvatarGroup::new()
        .child(Avatar::new("HK"))
        .child(Avatar::new("ZD"))
        .child(Avatar::new("FR"))
        .child(Avatar::new("RS"))
}
