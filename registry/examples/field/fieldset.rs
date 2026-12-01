//! Fieldset
//!
//! `FieldSet` groups related fields under a legend and description, like a `<fieldset>`.
//! @order 5

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::field::{Field, FieldSet};
use crate::ui::input::TextInput;

pub fn field_fieldset(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let street = window.use_keyed_state("field-fieldset-street", cx, |_, cx| {
        TextInput::new(cx).placeholder("123 Main St")
    });
    let city = window.use_keyed_state("field-fieldset-city", cx, |_, cx| {
        TextInput::new(cx).placeholder("New York")
    });
    let postal = window.use_keyed_state("field-fieldset-postal", cx, |_, cx| {
        TextInput::new(cx).placeholder("90502")
    });

    div().w(px(384.)).child(
        FieldSet::new()
            .legend("Address Information")
            .description("We need your address to deliver your order.")
            .child(Field::new().label("Street Address").child(street))
            .child(
                div()
                    .flex()
                    .gap_4()
                    .child(div().flex_1().child(Field::new().label("City").child(city)))
                    .child(div().flex_1().child(Field::new().label("Postal Code").child(postal))),
            ),
    )
}
