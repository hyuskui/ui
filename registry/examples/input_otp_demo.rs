use gpui::{prelude::*, App, Window};

use crate::ui::input_otp::InputOtp;

pub fn input_otp_demo(window: &mut Window, cx: &mut App) -> impl IntoElement {
    // InputOtp is an Entity like TextInput: create it once with `cx.new` in your own view and
    // `cx.subscribe` to `OtpEvent::Complete` to verify the code.
    window.use_keyed_state("code", cx, |_, cx| InputOtp::new(6, cx).default_value("123456"))
}
