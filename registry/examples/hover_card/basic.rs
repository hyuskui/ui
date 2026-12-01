//! Basic
//!
//! A link that previews a profile while the pointer rests on it. The card stays open while you
//! move onto it.
//! @order 1
//! @height 320

use std::time::Duration;

use gpui::{div, prelude::*, px, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::hover_card::HoverCard;

pub fn hover_card_basic(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();

    HoverCard::new("hover-card-basic")
        .open_delay(Duration::from_millis(10))
        .close_delay(Duration::from_millis(100))
        .trigger(
            Button::new("hover-card-basic-trigger", "Hover Here")
                .variant(ButtonVariant::Link)
                .size(ButtonSize::Sm),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_0p5()
                .line_height(px(20.0))
                .child(div().font_weight(FontWeight::SEMIBOLD).child("@nextjs"))
                .child("The React Framework – created and maintained by @vercel.")
                .child(
                    div()
                        .mt_1()
                        .text_xs()
                        .line_height(px(16.0))
                        .text_color(theme.muted_foreground)
                        .child("Joined December 2021"),
                ),
        )
}
