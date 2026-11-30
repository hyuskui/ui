//! Spacing
//!
//! `spacing` sets the gap between sections and the inset of their content to any value, here
//! 16px beside 32px.
//! @order 2

use gpui::{div, prelude::*, px, AnyElement, Pixels};

use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::card::Card;

pub fn card_spacing() -> impl IntoElement {
    div()
        .flex()
        .items_start()
        .gap_4()
        .child(terms("card-spacing-16", px(16.0)))
        .child(terms("card-spacing-32", px(32.0)))
}

fn terms(id: &'static str, spacing: Pixels) -> AnyElement {
    div()
        .w(px(270.0))
        .child(
            Card::new()
                .spacing(spacing)
                .title("Terms of Service")
                .description("Review the terms before accepting the agreement.")
                .child(
                    div()
                        .text_sm()
                        .child("By continuing, you agree to keep your account credentials secure."),
                )
                .footer(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            Button::new((id, 0usize), "Decline")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm),
                        )
                        .child(Button::new((id, 1usize), "Accept").size(ButtonSize::Sm)),
                ),
        )
        .into_any_element()
}
