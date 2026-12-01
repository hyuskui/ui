//! Image
//!
//! `cover` places an image edge to edge above the header, and `action` pins a badge beside the
//! title. A flat gradient stands in for shadcn's darkened grayscale photo, whose host doesn't
//! allow loading it here; round the cover's top corners to match the card.
//! @order 4

use gpui::{div, linear_color_stop, linear_gradient, prelude::*, px, rgb, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::Button;
use crate::ui::card::Card;

pub fn card_image(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let dark = theme.background.l < 0.5;
    // The photo after `grayscale brightness-60` (`brightness-40` in dark mode) under black/35.
    let (from, to) = if dark { (0x373737, 0x333333) } else { (0x535353, 0x4d4d4d) };
    let cover = div()
        // aspect-video at 384px wide
        .h(px(216.0))
        .rounded_t(theme.radius_xl())
        .bg(linear_gradient(135.0, linear_color_stop(rgb(from), 0.0), linear_color_stop(rgb(to), 1.0)));

    div().w(px(384.0)).child(
        Card::new()
            .cover(cover)
            .title("Design systems meetup")
            .description("A practical talk on component APIs, accessibility, and shipping faster.")
            // In the browser the badge sits on the action's 20px text line, a pixel below its top.
            .action(div().pt(px(1.0)).child(Badge::new("Featured").variant(BadgeVariant::Secondary)))
            .footer(div().w_full().flex().flex_col().child(Button::new("card-image-view", "View Event"))),
    )
}
