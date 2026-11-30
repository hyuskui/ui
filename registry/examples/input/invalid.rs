//! Invalid
//!
//! `invalid(true)` draws the destructive border, like `aria-invalid`. Give the `Field` an
//! `error` so the label and message match.
//! @order 4

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::field::Field;
use crate::ui::input::TextInput;

pub fn input_invalid(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let input = window.use_keyed_state("input-invalid", cx, |_, cx| {
        TextInput::new(cx).placeholder("Error").invalid(true)
    });

    div().w(px(360.)).child(
        Field::new()
            .label("Invalid Input")
            .error("This field contains validation errors.")
            .child(input),
    )
}
