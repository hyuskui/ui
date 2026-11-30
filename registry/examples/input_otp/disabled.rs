//! Disabled
//!
//! `disabled(true)` dims the slots and ignores focus, typing and paste. `default_value` fills in
//! a code to show.
//! @order 3

use gpui::{div, prelude::*, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::input_otp::InputOtp;

pub fn input_otp_disabled(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let code = window.use_keyed_state("input-otp-disabled", cx, |_, cx| {
        InputOtp::new(6, cx)
            .group_size(3)
            .default_value("123456")
            .disabled(true)
    });

    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .text_color(cx.theme().foreground)
                .opacity(0.5)
                .child("Verification code"),
        )
        .child(code)
}
