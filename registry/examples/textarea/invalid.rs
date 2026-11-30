//! Invalid
//!
//! `invalid(true)` draws the destructive border, like `aria-invalid`. Give the `Field` an
//! `error` so the label and message match.
//! @order 3

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::field::Field;
use crate::ui::textarea::Textarea;

pub fn textarea_invalid(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let message = window.use_keyed_state("textarea-invalid-message", cx, |_, cx| {
        Textarea::new(cx)
            .placeholder("Type your message here.")
            .invalid(true)
    });

    div().w(px(360.)).child(
        Field::new()
            .label("Message")
            .error("Please enter a valid message.")
            .child(message),
    )
}
