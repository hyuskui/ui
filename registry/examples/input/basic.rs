//! Basic
//!
//! A `TextInput` on its own.
//! @order 1

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::input::TextInput;

pub fn input_basic(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let input = window.use_keyed_state("input-basic", cx, |_, cx| TextInput::new(cx).placeholder("Enter text"));

    div().w(px(320.)).child(input)
}
