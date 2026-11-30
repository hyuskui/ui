//! Avatar
//!
//! Pass an `Avatar` as the media when the empty state is about a person.
//! @order 3

use gpui::{div, prelude::*, px};

use crate::ui::avatar::Avatar;
use crate::ui::button::{Button, ButtonSize};
use crate::ui::empty::Empty;

pub fn empty_avatar() -> impl IntoElement {
    div().w(px(440.0)).child(
        Empty::new("User Offline")
            .description("This user is currently offline. You can leave a message to notify them.")
            .media(Avatar::new("LR").size(px(48.0)))
            .child(Button::new("empty-avatar-message", "Leave Message").size(ButtonSize::Sm)),
    )
}
