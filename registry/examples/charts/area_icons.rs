//! Area Chart - Icons
//!
//! `ChartSeries::icon` shows an SVG in the legend instead of a color square.
//! @order 8

use gpui::{div, prelude::*, px, svg, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::card::Card;
use crate::ui::chart::{{Chart, ChartKind, ChartSeries}};

const TRENDING_UP: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M16 7h6v6"/><path d="m22 7-8.5 8.5-5-5L2 17"/></svg>"#;
const TRENDING_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M16 17h6v-6"/><path d="m22 17-8.5-8.5-5 5L2 7"/></svg>"#;

pub fn chart_area_icons(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new()
            .title("Area Chart - Icons")
            .description("Showing total visitors for the last 6 months")
            .child(
                Chart::new("area-icons", ChartKind::Area)
                    .categories(["Jan", "Feb", "Mar", "Apr", "May", "Jun"])
                    .series(ChartSeries::new("Desktop", [186.0, 305.0, 237.0, 73.0, 209.0, 214.0]).icon(TRENDING_DOWN))
                    .series(ChartSeries::new("Mobile", [80.0, 200.0, 120.0, 190.0, 130.0, 140.0]).icon(TRENDING_UP))
                    .stacked(true)
                    .y_axis(false),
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
