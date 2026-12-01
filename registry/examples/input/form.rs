//! Form
//!
//! A complete form: name, email with help text, phone and country side by side, an address and
//! the actions.
//! @order 13

use gpui::{div, prelude::*, px, App, SharedString, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::field::Field;
use crate::ui::input::TextInput;
use crate::ui::select::{Select, SelectOption};

const COUNTRIES: [(&str, &str); 3] = [("us", "United States"), ("uk", "United Kingdom"), ("ca", "Canada")];

pub fn input_form(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let name = window.use_keyed_state("input-form-name", cx, |_, cx| TextInput::new(cx).placeholder("Evil Rabbit"));
    let email = window.use_keyed_state("input-form-email", cx, |_, cx| {
        TextInput::new(cx).placeholder("john@example.com")
    });
    let phone = window.use_keyed_state("input-form-phone", cx, |_, cx| {
        TextInput::new(cx).placeholder("+1 (555) 123-4567")
    });
    let address = window.use_keyed_state("input-form-address", cx, |_, cx| TextInput::new(cx).placeholder("123 Main St"));
    let country = window.use_keyed_state("input-form-country", cx, |_, _| SharedString::from("us"));
    let open = window.use_keyed_state("input-form-country-open", cx, |_, _| false);

    let select = COUNTRIES
        .iter()
        .fold(
            Select::new("input-form-country-select", Some(country.read(cx).clone()), *open.read(cx)).width(px(184.)),
            |select, (value, label)| select.option(SelectOption::new(*value, *label)),
        )
        .on_open_change({
            let open = open.clone();
            move |next, _, cx| open.update(cx, |open, cx| {
                *open = *next;
                cx.notify();
            })
        })
        .on_change(move |value: &SharedString, _, cx| {
            country.update(cx, |country, cx| {
                *country = value.clone();
                cx.notify();
            })
        });

    // `FieldGroup`: 20px between fields; the phone and country share a row 16px apart.
    div()
        .w(px(384.))
        .flex()
        .flex_col()
        .gap_5()
        .child(Field::new().label("Name").child(name))
        .child(
            Field::new()
                .label("Email")
                .description("We'll never share your email with anyone.")
                .child(email),
        )
        .child(
            div()
                .flex()
                .gap_4()
                .child(div().flex_1().child(Field::new().label("Phone").child(phone)))
                .child(div().flex_1().child(Field::new().label("Country").child(select))),
        )
        .child(Field::new().label("Address").child(address))
        .child(
            div()
                .flex()
                .gap_2()
                .child(Button::new("input-form-cancel", "Cancel").variant(ButtonVariant::Outline))
                .child(Button::new("input-form-submit", "Submit")),
        )
}
