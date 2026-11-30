//! Basic
//!
//! Rest the pointer on the link to preview a profile. The card stays open while you move onto it.
//! @order 1

use gpui::{div, prelude::*, px, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::avatar::Avatar;
use crate::ui::hover_card::HoverCard;

pub fn hover_card_basic(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();

    HoverCard::new("hover-card-basic")
        .width(px(320.0))
        .trigger(
            div()
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .underline()
                .cursor_pointer()
                .child("Hover Here"),
        )
        .child(
            div()
                .flex()
                .gap_4()
                .child(Avatar::new("HU").size(px(40.0)))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(div().font_weight(FontWeight::SEMIBOLD).child("@hyuskui"))
                        .child("Beautifully designed components for GPUI, copied into your app.")
                        .child(
                            div()
                                .pt_1()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child("Joined December 2025"),
                        ),
                ),
        )
}
