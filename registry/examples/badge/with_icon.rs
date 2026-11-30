//! With Icon
//!
//! `leading` and `trailing` place a 12px icon before or after the label. Tint the icon with the
//! badge's text color.
//! @order 2

use gpui::{div, prelude::*, px, svg, App, Hsla, Svg, Window};

use crate::theme::ActiveTheme;
use crate::ui::badge::{Badge, BadgeVariant};

const BADGE_CHECK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76Z"/><path d="m9 12 2 2 4-4"/></svg>"#;
const BOOKMARK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z"/></svg>"#;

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
