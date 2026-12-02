//! Area Chart - Icons
//!
//! `ChartSeries::icon` shows an SVG in the legend instead of a color square.
//! @order 8

use gpui::{div, prelude::*, px, svg, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::card::{Card, CardStyle};
use crate::ui::chart::{Curve, chart_colors, Chart, ChartKind, ChartSeries, Indicator};
use crate::icons::{TRENDING_DOWN, TRENDING_UP};

pub fn chart_area_icons(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    // shadcn draws mobile first, under desktop, each in its configured color.
    let colors = chart_colors(cx.theme());
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new().style(CardStyle::NewYork)
            .title("Area Chart - Icons")
            .description("Showing total visitors for the last 6 months")
            .child(
                Chart::new("area-icons", ChartKind::Area).recharts_ticks(true)
                    // shadcn sets `margin={{ left, right }}`, which zeroes Recharts' 5px above and below.
                    .margin_top(px(0.0))
                    .margin_bottom(px(0.0))
                    .curve(Curve::Natural)
                    .categories(["Jan", "Feb", "Mar", "Apr", "May", "Jun"])
                    .series(ChartSeries::new("Mobile", [80.0, 200.0, 120.0, 190.0, 130.0, 140.0]).icon(TRENDING_UP).color(colors[1]))
                    .series(ChartSeries::new("Desktop", [186.0, 305.0, 237.0, 73.0, 209.0, 214.0]).icon(TRENDING_DOWN).color(colors[0]))
                    .stacked(true)
                    .y_axis(false)
                    .indicator(Indicator::Line),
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
        // `leading-none`: 14px lines.
        .line_height(px(14.0))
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
