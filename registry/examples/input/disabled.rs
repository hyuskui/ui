//! Disabled
//!
//! `disabled(true)` dims the input and ignores focus and typing. Pass the same flag to the
//! `Field` to dim its label and description.
//! @order 4

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::field::Field;
use crate::ui::input::TextInput;

pub fn input_disabled(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let email = window.use_keyed_state("input-disabled-email", cx, |_, cx| {
        TextInput::new(cx).placeholder("Email").disabled(true)
    });

    div().w(px(320.)).child(
        Field::new()
            .label("Email")
            .description("This field is currently disabled.")
            .disabled(true)
            .child(email),
    )
}
