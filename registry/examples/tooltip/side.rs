//! Side
//!
//! `side` places the tooltip to the left, top (the default), bottom or right of the trigger.
//! @order 1
//! @height 288

use gpui::{div, prelude::*};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::popover::Side;
use crate::ui::tooltip::Tooltip;

pub fn tooltip_side() -> impl IntoElement {
    let sides = [("Left", Side::Left), ("Top", Side::Top), ("Bottom", Side::Bottom), ("Right", Side::Right)];

    div().flex().gap_2().children(sides.into_iter().map(|(label, side)| {
        Tooltip::new(("tooltip-side", side as usize), "Add to library")
            .side(side)
            .trigger(Button::new(("tooltip-side-trigger", side as usize), label).variant(ButtonVariant::Outline))
    }))
}
