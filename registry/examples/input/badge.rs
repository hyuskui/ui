//! Badge
//!
//! Build your own label row to put a `Badge` beside the label text.
//! @order 8

use gpui::{div, prelude::*, px, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::input::TextInput;

pub fn input_badge(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let webhook = window.use_keyed_state("input-badge-webhook", cx, |_, cx| {
        TextInput::new(cx).placeholder("https://api.example.com/webhook")
    });

    div()
        .w(px(360.))
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .text_color(cx.theme().foreground)
                .child("Webhook URL")
                .child(Badge::new("Beta").variant(BadgeVariant::Secondary)),
        )
        .child(webhook)
}
