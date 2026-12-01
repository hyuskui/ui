//! Field
//!
//! Wrap a textarea in a `Field` for a label and helper text.
//! @order 1

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::field::Field;
use crate::ui::textarea::Textarea;

pub fn textarea_field(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let message = window.use_keyed_state("textarea-field-message", cx, |_, cx| {
        Textarea::new(cx).placeholder("Type your message here.")
    });

    div().w(px(320.)).child(
        Field::new()
            .label("Message")
            .description("Enter your message below.")
            .description_first(true)
            .child(message),
    )
}
