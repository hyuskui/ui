//! Sides
//!
//! `side` opens the card to the left, top, bottom (the default) or right of the trigger. Near a
//! window edge it flips to the side with room.
//! @order 2
//! @height 352

use std::time::Duration;

use gpui::{div, prelude::*, px, App, FontWeight, Window};

use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::hover_card::HoverCard;
use crate::ui::popover::Side;

const SIDES: [(&str, Side); 4] = [("left", Side::Left), ("top", Side::Top), ("bottom", Side::Bottom), ("right", Side::Right)];

pub fn hover_card_sides(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    div().flex().flex_wrap().justify_center().gap_2().children(SIDES.into_iter().enumerate().map(|(ix, (side, placement))| {
        // The trigger reads "Left", like shadcn's `capitalize`.
        let label = format!("{}{}", side[..1].to_uppercase(), &side[1..]);
        HoverCard::new(("hover-card-side", ix))
            .side(placement)
            .open_delay(Duration::from_millis(100))
            .close_delay(Duration::from_millis(100))
            .trigger(
                Button::new(("hover-card-side-trigger", ix), label)
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .line_height(px(20.0))
                    .child(div().font_weight(FontWeight::MEDIUM).child("Hover Card"))
                    .child(format!("This hover card appears on the {side} side of the trigger.")),
            )
    }))
}
