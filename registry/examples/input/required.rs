//! Required
//!
//! `Field::required` marks the label with an asterisk. It is display only, so check the value
//! yourself before submitting.
//! @order 7

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::field::Field;
use crate::ui::input::TextInput;

pub fn input_required(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let input = window.use_keyed_state("input-required", cx, |_, cx| {
        TextInput::new(cx).placeholder("This field is required")
    });

    div().w(px(360.)).child(
        Field::new()
            .label("Required Field")
            .required(true)
            .description("This field must be filled out.")
            .child(input),
    )
}
