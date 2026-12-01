//! Invalid
//!
//! `invalid(true)` draws the destructive border and ring, like `aria-invalid`. Mark the `Field`
//! invalid too so its label turns destructive.
//! @order 5

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::field::Field;
use crate::ui::input::TextInput;

pub fn input_invalid(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let input = window.use_keyed_state("input-invalid", cx, |_, cx| {
        TextInput::new(cx).placeholder("Error").invalid(true)
    });

    div().w(px(320.)).child(
        Field::new()
            .label("Invalid Input")
            .invalid(true)
            .description("This field contains validation errors.")
            .child(input),
    )
}
