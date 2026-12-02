//! Line Chart - Custom Label
//!
//! `category_labels(true)` writes each point's category, here a browser, instead of its value.
//! @order 10

use gpui::{div, prelude::*, px, svg, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::card::{Card, CardStyle};
use crate::ui::chart::{Curve, chart_colors, Chart, ChartKind, ChartSeries};
use crate::icons::TRENDING_UP;

pub fn chart_line_custom_label(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let colors = chart_colors(cx.theme());
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new().style(CardStyle::NewYork)
            .title("Line Chart - Custom Label")
            .description("January - June 2024")
            .child(
                Chart::new("line-custom-label", ChartKind::Line).recharts_ticks(true)
                    .curve(Curve::Natural)
                    .categories(["Chrome", "Safari", "Firefox", "Edge", "Other"])
                    // The line and every dot in `--color-visitors` (`--chart-2`).
                    .series(ChartSeries::new("Visitors", [275.0, 200.0, 187.0, 173.0, 90.0]).color(colors[1]))
                    .dots(true)
                    .labels(true)
                    .category_labels(true)
                    .active_dot_size(px(14.0))
                    // shadcn's `margin={{ top: 24, left: 24, right: 24 }}`.
                    .margin_top(px(24.0))
                    .margin_bottom(px(0.0))
                    .inset_x(px(24.0))
                    .x_axis(false)
                    .y_axis(false)
                    .legend(false),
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
        .child(div().text_color(theme.muted_foreground).child("Showing total visitors for the last 6 months"))
}
