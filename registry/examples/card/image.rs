//! Image
//!
//! `cover` places an image edge to edge above the header. A gradient stands in for the photo
//! here; round its top corners to match the card.
//! @order 3

use gpui::{div, linear_color_stop, linear_gradient, prelude::*, px, rgb, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::Button;
use crate::ui::card::{Card, CardSize};

pub fn card_image(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let radius = cx.theme().radius * 1.5;
    let cover = div()
        .relative()
        .h(px(120.0))
        .rounded_t(radius)
        .bg(linear_gradient(
            135.0,
            linear_color_stop(rgb(0x6366f1), 0.0),
            linear_color_stop(rgb(0xec4899), 1.0),
        ))
        .child(
            div()
                .absolute()
                .top_3()
                .left_3()
                .child(Badge::new("Featured").variant(BadgeVariant::Secondary)),
        );

    div().w(px(320.0)).child(
        Card::new()
            .size(CardSize::Sm)
            .cover(cover)
            .title("Design systems meetup")
            .description("A practical talk on component APIs, accessibility, and shipping faster.")
            .footer(Button::new("card-image-view", "View Event")),
    )
}
