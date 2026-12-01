//! Form
//!
//! A login verification card with large slots. Resend Code clears the code.
//! @order 8

use gpui::{div, prelude::*, px, App, FontWeight, Window};

use crate::icons::{icon, ROTATE_CW};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::card::Card;
use crate::ui::input_otp::InputOtp;

pub fn input_otp_form(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let code = window.use_keyed_state("input-otp-form", cx, |_, cx| {
        InputOtp::new(6, cx)
            .group_size(3)
            // `h-12 w-11 text-xl` slots, `mx-2` around the separator.
            .slot_size(px(44.), px(48.), px(20.))
            .separator_gap(px(8.))
    });
    let resend = code.clone();
    let theme = cx.theme();
    let (fg, muted_fg) = (theme.foreground, theme.muted_foreground);

    let link = |text: &'static str| div().underline().child(text);

    // shadcn's card is `max-w-md` but only as wide as the slots need.
    div().w(px(337.)).child(
        Card::new()
            .title("Verify your login")
            .description("Enter the verification code we sent to your email address: m@example.com.")
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_sm()
                                    .line_height(px(19.25))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(fg)
                                    .child("Verification code"),
                            )
                            .child(
                                Button::new("input-otp-form-resend", "Resend Code")
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Xs)
                                    .leading(icon(ROTATE_CW).size(px(12.)).text_color(fg))
                                    .on_click(move |_, window, cx| {
                                        resend.update(cx, |otp, cx| otp.set_value("", window, cx));
                                    }),
                            ),
                    )
                    .child(code)
                    .child(
                        div()
                            .text_sm()
                            .line_height(px(21.))
                            .text_color(muted_fg)
                            .child(link("I no longer have access to this email address.")),
                    ),
            )
            .footer(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(Button::new("input-otp-form-verify", "Verify"))
                    .child(
                        div()
                            .flex()
                            .gap_1()
                            .text_sm()
                            .text_color(muted_fg)
                            .child("Having trouble signing in?")
                            .child(link("Contact support")),
                    ),
            ),
    )
}
