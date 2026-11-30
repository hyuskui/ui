//! Label in Field
//!
//! Stack a `Label` above its input to name each field of a form. For helper text and errors as
//! well, use the Field component.
//! @order 1

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::input::TextInput;
use crate::ui::label::Label;

pub fn label_in_field(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let name = window.use_keyed_state("label-card-name", cx, |_, cx| {
        TextInput::new(cx).placeholder("Evil Rabbit")
    });
    let number = window.use_keyed_state("label-card-number", cx, |_, cx| {
        TextInput::new(cx).placeholder("1234 5678 9012 3456")
    });
    let expiry = window.use_keyed_state("label-card-expiry", cx, |_, cx| {
        TextInput::new(cx).placeholder("MM/YY")
    });
    let cvv = window.use_keyed_state("label-card-cvv", cx, |_, cx| {
        TextInput::new(cx).placeholder("123")
    });

    let field = |label: &'static str, input| {
        div().flex().flex_col().gap_2().child(Label::new(label)).child(input)
    };

    div()
        .w(px(360.0))
        .flex()
        .flex_col()
        .gap_5()
        .child(field("Name on Card", name))
        .child(field("Card Number", number))
        .child(
            div()
                .flex()
                .gap_4()
                .child(div().flex_1().child(field("Expires", expiry)))
                .child(div().flex_1().child(field("CVV", cvv))),
        )
}
