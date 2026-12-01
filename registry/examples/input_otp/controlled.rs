//! Controlled
//!
//! Read the code with `value()` on every render; change it from outside with `set_value`.
//! @order 4

use gpui::{div, prelude::*, App, Window};

use crate::ui::input_otp::InputOtp;

pub fn input_otp_controlled(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let code = window.use_keyed_state("input-otp-controlled", cx, |_, cx| InputOtp::new(6, cx));
    let value = code.read(cx).value();
    let status = if value.is_empty() {
        "Enter your one-time password.".to_string()
    } else {
        format!("You entered: {value}")
    };

    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(code)
        .child(div().w_full().text_center().text_sm().child(status))
}
