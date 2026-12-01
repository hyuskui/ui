//! Input
//!
//! Text inputs, each in a `Field` with a label and helper text under the control.
//! @order 1

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::field::Field;
use crate::ui::input::TextInput;

pub fn field_input(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let username = window.use_keyed_state("field-input-username", cx, |_, cx| {
        TextInput::new(cx).placeholder("Max Leiter")
    });
    let password = window.use_keyed_state("field-input-password", cx, |_, cx| {
        TextInput::new(cx).placeholder("••••••••").password()
    });

    div()
        .w(px(320.))
        .flex()
        .flex_col()
        .gap_5()
        .child(
            Field::new()
                .label("Username")
                .description("Choose a unique username for your account.")
                .child(username),
        )
        .child(
            Field::new()
                .label("Password")
                .description("Must be at least 8 characters long.")
                .description_first(true)
                .child(password),
        )
}
