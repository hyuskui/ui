//! Bar Chart - Negative
//!
//! Bars below zero grow downward. Each bar takes a color by its sign.
//! @order 10

use gpui::{div, prelude::*, px, svg, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::card::{Card, CardStyle};
use crate::ui::chart::{chart_colors, Chart, ChartKind, ChartSeries, Indicator};
use crate::icons::TRENDING_UP;

pub fn chart_bar_negative(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let colors = chart_colors(cx.theme());
    const VISITORS: [f64; 6] = [186.0, 205.0, -207.0, 173.0, -209.0, 214.0];
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new().style(CardStyle::NewYork)
            .title("Bar Chart - Negative")
            .description("January - June 2024")
            .child(
                // No axes; each bar is labeled with its month in its own color (`<LabelList
                // dataKey="month" />` among per-cell fills), with square corners.
                Chart::new("bar-negative", ChartKind::Bar).recharts_ticks(true)
                    .categories(["January", "February", "March", "April", "May", "June"])
                    .series(ChartSeries::new("Visitors", VISITORS).colors(VISITORS.map(|v| if v < 0.0 { colors[1] } else { colors[0] })))
                    .labels(true)
                    .category_labels(true)
                    .labels_in_bar_color(true)
                    .x_axis(false)
                    .y_axis(false)
                    .legend(false)
                    .tooltip_label(false)
                    .indicator(Indicator::None)
                    .bar_radius(px(0.0))
                    .inset_x(px(5.0)),
            )
            .footer(footer(cx)),
    )
}

/// The two lines under every chart card: the headline trend and the period.
fn footer(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    // `flex-col items-start gap-2 text-sm`, each line `leading-none`.
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(8.0))
        .text_sm()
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
        .child(div().text_color(theme.muted_foreground).child("Showing total visitors for the last 6 months"))
}
