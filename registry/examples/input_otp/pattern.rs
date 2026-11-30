//! Pattern
//!
//! By default only digits are accepted: letters and symbols are dropped as you type or paste,
//! like shadcn/ui's `REGEXP_ONLY_DIGITS`. See Alphanumeric for letters too.
//! @order 1

use gpui::{div, prelude::*, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::input_otp::InputOtp;

pub fn input_otp_pattern(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let code = window.use_keyed_state("input-otp-pattern", cx, |_, cx| InputOtp::new(6, cx));

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .child(code)
        .child(
            div()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child("Digits only. Try typing a letter."),
        )
}
