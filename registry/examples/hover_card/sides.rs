//! Sides
//!
//! `side` opens the card to the left, top, bottom (the default) or right of the trigger; `align`
//! lines it up along that side. Near a window edge it flips to the side with room.
//! @order 2

use gpui::{div, prelude::*, px, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::hover_card::HoverCard;
use crate::ui::popover::Side;

pub fn hover_card_sides(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let sides = [("Left", Side::Left), ("Top", Side::Top), ("Bottom", Side::Bottom), ("Right", Side::Right)];

    div().flex().gap_2().children(sides.into_iter().map(|(label, side)| {
        HoverCard::new(("hover-card-side", side as usize))
            .side(side)
            .width(px(200.0))
            .trigger(Button::new(("hover-card-side-trigger", side as usize), label).variant(ButtonVariant::Outline))
            .child(
                div()
                    .text_color(theme.muted_foreground)
                    .child(format!("This card opens on the {} side.", label.to_lowercase())),
            )
    }))
}
