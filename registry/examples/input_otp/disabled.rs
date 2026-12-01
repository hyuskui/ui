//! Disabled
//!
//! `disabled(true)` dims the slots and ignores focus and typing.
//! @order 3

use gpui::{prelude::*, App, Window};

use crate::ui::input_otp::InputOtp;

pub fn input_otp_disabled(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("input-otp-disabled", cx, |_, cx| {
        InputOtp::new(6, cx).group_size(3).default_value("123456").disabled(true)
    })
}
