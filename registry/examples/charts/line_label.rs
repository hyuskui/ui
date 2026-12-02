//! Line Chart - Label
//!
//! `labels(true)` writes each value above its point.
//! @order 9

use gpui::{div, prelude::*, px, svg, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::card::{Card, CardStyle};
use crate::ui::chart::{Curve, Chart, ChartKind, ChartSeries};
use crate::icons::TRENDING_UP;

pub fn chart_line_label(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new().style(CardStyle::NewYork)
            .title("Line Chart - Label")
            .description("January - June 2024")
            .child(
                Chart::new("line-label", ChartKind::Line).recharts_ticks(true)
                    .curve(Curve::Natural)
                    .categories(["Jan", "Feb", "Mar", "Apr", "May", "Jun"])
                    .series(ChartSeries::new("Desktop", [186.0, 305.0, 237.0, 73.0, 209.0, 214.0]))
                    .labels(true)
                    .dots(true)
                    .active_dot_size(px(14.0))
                    .y_axis(false)
                    .legend(false)
                    // shadcn's `margin={{ top: 20 }}` makes room for the labels.
                    .margin_top(px(20.0))
                    .margin_bottom(px(0.0)),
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
