//! Invalid
//!
//! `invalid(true)` turns the slot borders and focus ring destructive, like `aria-invalid`. Use
//! `set_invalid` to toggle it after checking a code.
//! @order 5

use gpui::{div, prelude::*, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::input_otp::InputOtp;

pub fn input_otp_invalid(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let code = window.use_keyed_state("input-otp-invalid", cx, |_, cx| {
        InputOtp::new(6, cx)
            .group_size(3)
            .default_value("000000")
            .invalid(true)
    });

    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(code)
        .child(
            div()
                .text_sm()
                .text_color(cx.theme().destructive)
                .child("Invalid code. Please try again."),
        )
}
