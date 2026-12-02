//! Line Chart - Dots Colors
//!
//! `ChartSeries::colors` gives each dot its own color while the line keeps the series color.
//! @order 8

use gpui::{div, prelude::*, px, svg, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::card::{Card, CardStyle};
use crate::ui::chart::{Curve, chart_colors, Chart, ChartKind, ChartSeries};
use crate::icons::TRENDING_UP;

pub fn chart_line_dots_colors(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let colors = chart_colors(cx.theme());
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new().style(CardStyle::NewYork)
            .title("Line Chart - Dots Colors")
            .description("January - June 2024")
            .child(
                Chart::new("line-dots-colors", ChartKind::Line).recharts_ticks(true)
                    .curve(Curve::Natural)
                    .categories(["Chrome", "Safari", "Firefox", "Edge", "Other"])
                    // The line in `--chart-2` and each browser's dot in its own color, with
                    // shadcn's 24px side margins and no x-axis.
                    .series(ChartSeries::new("Visitors", [275.0, 200.0, 187.0, 173.0, 90.0]).color(colors[1]).colors(colors))
                    .dots(true)
                    // shadcn draws `<Dot r={5} />`: 10px plus its 1px stroke.
                    .dot_size(px(11.0))
                    // shadcn's `margin={{ top: 24, left: 24, right: 24 }}`.
                    .margin_top(px(24.0))
                    .margin_bottom(px(0.0))
                    .inset_x(px(24.0))
                    .x_axis(false)
                    .y_axis(false)
                    .legend(false)
                    .tooltip_label(false),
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
