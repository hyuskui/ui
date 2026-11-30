//! Grid
//!
//! Two fields side by side, each growing to half the row.
//! @order 6

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::field::Field;
use crate::ui::input::TextInput;

pub fn input_grid(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let first = window.use_keyed_state("input-grid-first", cx, |_, cx| {
        TextInput::new(cx).placeholder("Jordan")
    });
    let last = window.use_keyed_state("input-grid-last", cx, |_, cx| {
        TextInput::new(cx).placeholder("Lee")
    });

    div()
        .w(px(420.))
        .flex()
        .gap_4()
        .child(div().flex_1().child(Field::new().label("First Name").child(first)))
        .child(div().flex_1().child(Field::new().label("Last Name").child(last)))
}
