use gpui::{div, prelude::*, px};

use crate::ui::avatar::Avatar;
use crate::ui::badge::Badge;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::item::{Item, ItemSize, ItemVariant};

pub fn item_demo() -> impl IntoElement {
    div()
        .w(px(440.0))
        .flex()
        .flex_col()
        .gap_3()
        .child(
            Item::new("Two-factor authentication")
                .description("Verify sign-ins with a code from your authenticator app.")
                .variant(ItemVariant::Outline)
                .actions(
                    Button::new("enable-2fa", "Enable")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm),
                ),
        )
        .child(
            Item::new("Ada Lovelace")
                .description("Last seen 5 minutes ago")
                .media(Avatar::new("AL"))
                .variant(ItemVariant::Muted)
                .size(ItemSize::Sm)
                .actions(Badge::new("Owner")),
        )
        .child(
            Item::new("Your profile has been verified.")
                .size(ItemSize::Sm)
                .actions(
                    Button::new("view-profile", "View")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm),
                ),
        )
}
