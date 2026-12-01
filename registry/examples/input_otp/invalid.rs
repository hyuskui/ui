//! Invalid
//!
//! `invalid(true)` turns the slot borders destructive and rings each group, like
//! `aria-invalid`. Use `set_invalid` to toggle it after checking a code.
//! @order 5

use gpui::{prelude::*, App, Window};

use crate::ui::input_otp::InputOtp;

pub fn input_otp_invalid(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("input-otp-invalid", cx, |_, cx| {
        InputOtp::new(6, cx).group_size(2).default_value("000000").invalid(true)
    })
}
