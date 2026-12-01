//! Pattern
//!
//! By default only digits are accepted: letters and symbols are dropped as you type or paste,
//! like shadcn/ui's `REGEXP_ONLY_DIGITS`. See Alphanumeric for letters too.
//! @order 1

use gpui::{div, prelude::*, px, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::input_otp::InputOtp;

pub fn input_otp_pattern(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let code = window.use_keyed_state("input-otp-pattern", cx, |_, cx| InputOtp::new(6, cx));

    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .text_sm()
                .line_height(px(19.25))
                .font_weight(FontWeight::MEDIUM)
                .text_color(cx.theme().foreground)
                .child("Digits Only"),
        )
        .child(code)
}
