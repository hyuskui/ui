//! With Icon
//!
//! `leading` and `trailing` place a 12px icon before or after the label. Tint the icon with the
//! badge's text color.
//! @order 2

use gpui::{div, prelude::*, px, svg, App, Hsla, Svg, Window};

use crate::theme::ActiveTheme;
use crate::ui::badge::{Badge, BadgeVariant};
use crate::icons::{BADGE_CHECK, BOOKMARK};

pub fn badge_with_icon(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            Badge::new("Verified")
                .variant(BadgeVariant::Secondary)
                .leading(icon(BADGE_CHECK, theme.secondary_foreground)),
        )
        .child(
            Badge::new("Bookmark")
                .variant(BadgeVariant::Outline)
                .trailing(icon(BOOKMARK, theme.foreground)),
        )
}

fn icon(data: &'static [u8], color: Hsla) -> Svg {
    svg().data(data).flex_none().size(px(12.0)).text_color(color)
}
