use gpui::{prelude::*, px};

use crate::ui::avatar::Avatar;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::empty::Empty;

pub fn empty_demo() -> impl IntoElement {
    Empty::new("User offline")
        .description("This user is currently offline. Leave a message and they'll see it when they're back.")
        .media(Avatar::new("HK").size(px(48.0)))
        .outline(true)
        .child(Button::new("message", "Leave message").size(ButtonSize::Sm))
        .child(
            Button::new("retry", "Try again")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm),
        )
}
