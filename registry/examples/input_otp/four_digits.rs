//! Four Digits
//!
//! A four-slot PIN: pass the length to `InputOtp::new`.
//! @order 6

use gpui::{prelude::*, App, Window};

use crate::ui::input_otp::InputOtp;

pub fn input_otp_four_digits(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("input-otp-four-digits", cx, |_, cx| InputOtp::new(4, cx))
}
