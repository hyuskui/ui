//! Alphanumeric
//!
//! `alphanumeric()` accepts letters as well as digits, like `REGEXP_ONLY_DIGITS_AND_CHARS`.
//! @order 7

use gpui::{prelude::*, App, Window};

use crate::ui::input_otp::InputOtp;

pub fn input_otp_alphanumeric(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("input-otp-alphanumeric", cx, |_, cx| {
        InputOtp::new(6, cx).group_size(3).alphanumeric()
    })
}
