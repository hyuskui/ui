//! Avatar
//!
//! An `Avatar` or `AvatarGroup` as the media puts people at the start of the row.
//! @order 4

use gpui::{div, prelude::*, px};

use crate::ui::avatar::{Avatar, AvatarGroup};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::item::{Item, ItemVariant};

pub fn item_avatar() -> impl IntoElement {
    div()
        .w(px(440.0))
        .flex()
        .flex_col()
        .gap_3()
        .child(
            Item::new("Evil Rabbit")
                .description("Last seen 5 months ago")
                .variant(ItemVariant::Outline)
                .media(Avatar::new("ER"))
                .actions(
                    Button::new("item-avatar-message", "Message")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm),
                ),
        )
        .child(
            Item::new("No Team Members")
                .description("Invite your team to collaborate on this project.")
                .variant(ItemVariant::Outline)
                .media(
                    AvatarGroup::new()
                        .child(Avatar::new("CN"))
                        .child(Avatar::new("ML"))
                        .child(Avatar::new("ER")),
                )
                .actions(
                    Button::new("item-avatar-invite", "Invite")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm),
                ),
        )
}
