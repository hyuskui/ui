//! Tooltip - Line Indicator
//!
//! `indicator(Indicator::Line)` marks each series with a bar.
//! @order 2

use gpui::{div, prelude::*, px, svg, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::card::{Card, CardStyle};
use crate::ui::chart::{Chart, ChartKind, ChartSeries, Indicator};
use crate::icons::TRENDING_UP;

pub fn chart_tooltip_line_indicator(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new().style(CardStyle::NewYork)
            .title("Tooltip - Line Indicator")
            .description("Tooltip with a line indicator.")
            .child(
                Chart::new("tooltip-line-indicator", ChartKind::Bar).recharts_ticks(true)
                    .categories(["Mon", "Tue", "Wed", "Thu", "Fri", "Sat"])
                    .series(ChartSeries::new("Running", [450.0, 380.0, 520.0, 140.0, 600.0, 480.0]))
                    .series(ChartSeries::new("Swimming", [300.0, 420.0, 120.0, 550.0, 350.0, 400.0]))
                    .indicator(Indicator::Line)
                    .stacked(true)
                    .open_tooltip(1)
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
