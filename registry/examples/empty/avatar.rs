//! Avatar
//!
//! Pass an `Avatar` as the media when the empty state is about a person.
//! @order 3

use gpui::{div, prelude::*, px};

use crate::ui::avatar::Avatar;
use crate::ui::button::{Button, ButtonSize};
use crate::ui::empty::Empty;

pub fn empty_avatar() -> impl IntoElement {
    div().w(px(638.0)).child(
        Empty::new("User Offline")
            .description(
                "This user is currently offline. You can leave a message to notify them or try again later.",
            )
            .media(
                Avatar::new("LR")
                    .src("https://avatars.githubusercontent.com/u/124599?v=4")
                    .size(px(48.0))
                    .grayscale(true),
            )
            .child(Button::new("empty-avatar-message", "Leave Message").size(ButtonSize::Sm)),
    )
}
