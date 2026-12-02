//! Bar Chart - Horizontal
//!
//! `horizontal(true)` lays bars on their side, with months down the left.
//! @order 3

use gpui::{div, prelude::*, px, svg, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::card::{Card, CardStyle};
use crate::ui::chart::{Chart, ChartKind, ChartSeries};
use crate::icons::TRENDING_UP;

pub fn chart_bar_horizontal(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new().style(CardStyle::NewYork)
            .title("Bar Chart - Horizontal")
            .description("January - June 2024")
            .child(
                Chart::new("bar-horizontal", ChartKind::Bar).recharts_ticks(true)
                    .categories(["Jan", "Feb", "Mar", "Apr", "May", "Jun"])
                    .series(ChartSeries::new("Desktop", [186.0, 305.0, 237.0, 73.0, 209.0, 214.0]))
                    .horizontal(true)
                    .x_axis(false)
                    .legend(false)
                    .tooltip_label(false)
                    .bar_radius(px(5.0))
                    // No `CartesianGrid`; Recharts' 60px axis pulled 20px left by
                    // `margin={{ left: -20 }}`.
                    .grid(false)
                    .y_axis_width(px(40.0))
                    .margin_top(px(0.0))
                    .margin_bottom(px(0.0)),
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
