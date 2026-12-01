//! Field
//!
//! Wrap an input in a `Field` to give it a label and helper text.
//! @order 2

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::field::Field;
use crate::ui::input::TextInput;

pub fn input_field(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let username = window.use_keyed_state("input-field-username", cx, |_, cx| {
        TextInput::new(cx).placeholder("Enter your username")
    });

    div().w(px(320.)).child(
        Field::new()
            .label("Username")
            .description("Choose a unique username for your account.")
            .child(username),
    )
}
