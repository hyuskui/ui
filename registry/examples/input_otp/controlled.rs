//! Controlled
//!
//! Read the code with `value()` on every render and change it from outside with `set_value`.
//! @order 4

use gpui::{div, prelude::*, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::input_otp::InputOtp;

pub fn input_otp_controlled(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let code = window.use_keyed_state("input-otp-controlled", cx, |_, cx| InputOtp::new(6, cx));
    let value = code.read(cx).value();
    let status = if value.is_empty() {
        "Enter your one-time password.".to_string()
    } else {
        format!("You entered: {value}")
    };
    let (fill, clear) = (code.clone(), code.clone());

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .child(code)
        .child(div().text_sm().text_color(cx.theme().muted_foreground).child(status))
        .child(
            div()
                .flex()
                .gap_2()
                .child(
                    Button::new("input-otp-controlled-fill", "Fill 424242")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_click(move |_, window, cx| {
                            fill.update(cx, |otp, cx| otp.set_value("424242", window, cx));
                        }),
                )
                .child(
                    Button::new("input-otp-controlled-clear", "Clear")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .on_click(move |_, window, cx| {
                            clear.update(cx, |otp, cx| otp.set_value("", window, cx));
                        }),
                ),
        )
}
