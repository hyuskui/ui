//! Field Group
//!
//! Stack several fields with a shared set of actions. Reset clears every input with `set_text`.
//! @order 2

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::field::Field;
use crate::ui::input::TextInput;

pub fn input_field_group(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let name = window.use_keyed_state("input-field-group-name", cx, |_, cx| {
        TextInput::new(cx).placeholder("Jordan Lee")
    });
    let email = window.use_keyed_state("input-field-group-email", cx, |_, cx| {
        TextInput::new(cx).placeholder("name@example.com")
    });
    let inputs = [name.clone(), email.clone()];

    div()
        .w(px(360.))
        .flex()
        .flex_col()
        .gap_6()
        .child(Field::new().label("Name").child(name))
        .child(
            Field::new()
                .label("Email")
                .description("We'll send updates to this address.")
                .child(email),
        )
        .child(
            div()
                .flex()
                .gap_2()
                .child(
                    Button::new("input-field-group-reset", "Reset")
                        .variant(ButtonVariant::Outline)
                        .on_click(move |_, window, cx| {
                            for input in &inputs {
                                input.update(cx, |input, cx| input.set_text("", window, cx));
                            }
                        }),
                )
                .child(Button::new("input-field-group-submit", "Submit")),
        )
}
