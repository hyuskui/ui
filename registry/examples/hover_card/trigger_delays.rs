//! Trigger Delays
//!
//! `open_delay` sets how long the pointer must rest before the card opens (700ms by default), and
//! `close_delay` how long it lingers after the pointer leaves (300ms).
//! @order 3

use std::time::Duration;

use gpui::{div, prelude::*, px, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::hover_card::HoverCard;

pub fn hover_card_trigger_delays(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let cards = [
        ("Quick", 100, 100, "Opens after 100ms and closes 100ms after you leave."),
        ("Default", 700, 300, "Opens after 700ms and closes 300ms after you leave."),
        ("Patient", 1500, 800, "Opens after 1.5s and stays for 800ms after you leave."),
    ];

    div().flex().gap_2().children(cards.into_iter().enumerate().map(|(ix, (label, open, close, text))| {
        HoverCard::new(("hover-card-delay", ix))
            .open_delay(Duration::from_millis(open))
            .close_delay(Duration::from_millis(close))
            .width(px(220.0))
            .trigger(Button::new(("hover-card-delay-trigger", ix), label).variant(ButtonVariant::Outline))
            .child(div().text_color(theme.muted_foreground).child(text))
    }))
}
