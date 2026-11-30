//! Button
//!
//! Show a button's shortcut by putting a `Kbd` in its `trailing` slot.
//! @order 2

use gpui::{div, prelude::*};

use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::kbd::Kbd;

pub fn kbd_button() -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            Button::new("accept", "Accept")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .trailing(Kbd::new("⏎")),
        )
        .child(
            Button::new("cancel", "Cancel")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .trailing(Kbd::new("Esc")),
        )
}
