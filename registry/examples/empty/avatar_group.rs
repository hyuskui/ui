//! Avatar Group
//!
//! Pass an `AvatarGroup` as the media to show who the empty space is waiting on.
//! @order 4

use gpui::{div, prelude::*, px};

use crate::ui::avatar::{Avatar, AvatarGroup};
use crate::ui::button::{Button, ButtonSize};
use crate::ui::empty::Empty;

pub fn empty_avatar_group() -> impl IntoElement {
    div().w(px(440.0)).child(
        Empty::new("No Team Members")
            .description("Invite your team to collaborate on this project.")
            .media(
                AvatarGroup::new()
                    .child(Avatar::new("CN"))
                    .child(Avatar::new("ML"))
                    .child(Avatar::new("ER")),
            )
            .child(Button::new("empty-avatar-group-invite", "Invite Members").size(ButtonSize::Sm)),
    )
}
