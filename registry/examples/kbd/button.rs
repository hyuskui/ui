//! Button
//!
//! Show a button's shortcut by putting a `Kbd` in its `trailing` slot.
//! @order 2

use gpui::{div, prelude::*, px};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::kbd::Kbd;

pub fn kbd_button() -> impl IntoElement {
    Button::new("accept", "Accept")
        .variant(ButtonVariant::Outline)
        // shadcn nudges the key 2px right (`translate-x-0.5`).
        .trailing(div().relative().left(px(2.0)).child(Kbd::new("⏎")))
}
