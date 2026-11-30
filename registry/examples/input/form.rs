//! Form
//!
//! A complete form: fields in a grid, a multi-line address and actions at the end. Submit is
//! enabled once every required field has a value.
//! @order 10

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::field::Field;
use crate::ui::input::TextInput;

pub fn input_form(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let name = window.use_keyed_state("input-form-name", cx, |_, cx| {
        TextInput::new(cx).placeholder("Jordan Lee")
    });
    let email = window.use_keyed_state("input-form-email", cx, |_, cx| {
        TextInput::new(cx).placeholder("name@example.com")
    });
    let phone = window.use_keyed_state("input-form-phone", cx, |_, cx| {
        TextInput::new(cx).placeholder("+1 (555) 123-4567")
    });
    let address = window.use_keyed_state("input-form-address", cx, |_, cx| {
        TextInput::new(cx).placeholder("123 Main St").multi_line(2)
    });

    let complete = [&name, &email]
        .iter()
        .all(|input| !input.read(cx).text().trim().is_empty());
    let inputs = [name.clone(), email.clone(), phone.clone(), address.clone()];

    div()
        .w(px(420.))
        .flex()
        .flex_col()
        .gap_6()
        .child(Field::new().label("Name").required(true).child(name))
        .child(
            div()
                .flex()
                .gap_4()
                .child(div().flex_1().child(Field::new().label("Email").required(true).child(email)))
                .child(div().flex_1().child(Field::new().label("Phone").child(phone))),
        )
        .child(Field::new().label("Address").child(address))
        .child(
            div()
                .flex()
                .justify_end()
                .gap_2()
                .child(
                    Button::new("input-form-cancel", "Cancel")
                        .variant(ButtonVariant::Outline)
                        .on_click(move |_, window, cx| {
                            for input in &inputs {
                                input.update(cx, |input, cx| input.set_text("", window, cx));
                            }
                        }),
                )
                .child(Button::new("input-form-submit", "Submit").disabled(!complete)),
        )
}
