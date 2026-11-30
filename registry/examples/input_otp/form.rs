//! Form
//!
//! A login verification card. Verify stays disabled until the code is complete and correct; a
//! wrong code marks the field invalid, and Resend Code clears it.
//! @order 8

use gpui::{div, prelude::*, px, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::input_otp::InputOtp;

/// The code this demo accepts. In your app, check the code on your server instead.
const EXPECTED: &str = "123456";

pub fn input_otp_form(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let code = window.use_keyed_state("input-otp-form", cx, |_, cx| {
        InputOtp::new(6, cx).group_size(3)
    });
    let (complete, value) = (code.read(cx).is_complete(), code.read(cx).value());
    let invalid = complete && value != EXPECTED;
    code.update(cx, |otp, cx| otp.set_invalid(invalid, cx));
    let resend = code.clone();

    let theme = cx.theme();
    let (message, message_color) = if invalid {
        (format!("That code didn't match. Try {EXPECTED}."), theme.destructive)
    } else {
        ("Enter the 6-digit code sent to your email.".to_string(), theme.muted_foreground)
    };

    div()
        .w(px(380.))
        .flex()
        .flex_col()
        .gap_6()
        .p_6()
        .rounded(theme.radius)
        .border_1()
        .border_color(theme.border)
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.foreground)
                        .child("Verify your login"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child("We sent a code to jordan@example.com."),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme.foreground)
                                .child("Verification code"),
                        )
                        .child(
                            Button::new("input-otp-form-resend", "Resend Code")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(move |_, window, cx| {
                                    resend.update(cx, |otp, cx| otp.set_value("", window, cx));
                                }),
                        ),
                )
                .child(code)
                .child(div().text_sm().text_color(message_color).child(message)),
        )
        .child(Button::new("input-otp-form-verify", "Verify").disabled(!complete || invalid))
        .child(
            div()
                .text_sm()
                .text_color(theme.muted_foreground)
                .child("Having trouble signing in? Contact support."),
        )
}
