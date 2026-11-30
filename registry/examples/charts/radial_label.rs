//! Radial Chart - Label
//!
//! `labels(true)` names each ring at its start.
//! @order 2

use gpui::{div, prelude::*, px, svg, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::card::Card;
use crate::ui::chart::{RadialChart, Slice};

const TRENDING_UP: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M16 7h6v6"/><path d="m22 7-8.5 8.5-5-5L2 17"/></svg>"#;

pub fn chart_radial_label(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new()
            .title("Radial Chart - Label")
            .description("January - June 2024")
            .child(
                RadialChart::new("radial-label")
                    .size(px(240.0))
                    .bar(Slice::new("Chrome", 275.0))
                    .bar(Slice::new("Safari", 200.0))
                    .bar(Slice::new("Firefox", 187.0))
                    .bar(Slice::new("Edge", 173.0))
                    .bar(Slice::new("Other", 90.0))
                    // A small hole leaves each ring wide enough for its name.
                    .inner_radius(0.1)
                    .labels(true),
            )
            .footer(footer(cx)),
    )
}

/// The two lines under every chart card: the headline trend and the period.
fn footer(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .text_sm()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .font_weight(FontWeight::MEDIUM)
                .child("Trending up by 5.2% this month")
                .child(svg().data(TRENDING_UP).size(px(16.0)).text_color(theme.foreground)),
        )
        .child(div().text_color(theme.muted_foreground).child("January - June 2024"))
}
