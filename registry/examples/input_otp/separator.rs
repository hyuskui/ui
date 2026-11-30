//! Separator
//!
//! `group_size` splits the slots into groups with a separator between them. Here six slots
//! become three pairs.
//! @order 2

use gpui::{prelude::*, App, Window};

use crate::ui::input_otp::InputOtp;

pub fn input_otp_separator(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("input-otp-separator", cx, |_, cx| {
        InputOtp::new(6, cx).group_size(2)
    })
}
