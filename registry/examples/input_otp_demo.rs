use gpui::{div, prelude::*, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::input_otp::InputOtp;

pub fn input_otp_demo(window: &mut Window, cx: &mut App) -> impl IntoElement {
    // InputOtp is an Entity like TextInput: create it once with `cx.new` in your own view and
    // `cx.subscribe` to `OtpEvent::Complete` to verify the code.
    let code = window.use_keyed_state("code", cx, |_, cx| InputOtp::new(6, cx).group_size(3));
    let otp = code.read(cx);
    let status = if otp.is_complete() {
        format!("You entered: {}", otp.value())
    } else {
        "Enter your one-time password.".to_string()
    };

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .child(code)
        .child(div().text_sm().text_color(cx.theme().muted_foreground).child(status))
}
