//! Area Chart - Stacked Expanded
//!
//! `expanded(true)` scales every month to 100%, so the chart shows each series' share.
//! @order 7

use gpui::{div, prelude::*, px, svg, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::card::{Card, CardStyle};
use crate::ui::chart::{Curve, chart_colors, Chart, ChartKind, ChartSeries, Indicator};
use crate::icons::TRENDING_UP;

pub fn chart_area_stacked_expanded(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    // shadcn draws mobile first, under desktop, each in its configured color.
    let colors = chart_colors(cx.theme());
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new().style(CardStyle::NewYork)
            .title("Area Chart - Stacked Expanded")
            .description("Showing total visitors for the last 6months")
            .child(
                Chart::new("area-stacked-expanded", ChartKind::Area).recharts_ticks(true)
                    .curve(Curve::Natural)
                    .categories(["Jan", "Feb", "Mar", "Apr", "May", "Jun"])
                    // shadcn fills "other" at `fillOpacity={0.1}`, the others at 0.4.
                    .series(ChartSeries::new("Other", [45.0, 100.0, 150.0, 50.0, 100.0, 160.0]).color(colors[2]).fill_opacity(0.1))
                    .series(ChartSeries::new("Mobile", [80.0, 200.0, 120.0, 190.0, 130.0, 140.0]).color(colors[1]))
                    .series(ChartSeries::new("Desktop", [186.0, 305.0, 237.0, 73.0, 209.0, 214.0]).color(colors[0]))
                    .expanded(true)
                    // shadcn's `margin={{ top: 12 }}`.
                    .margin_top(px(12.0))
                    .margin_bottom(px(0.0))
                    .y_axis(false)
                    .legend(false)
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
