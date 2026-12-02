//! Bar Chart - Custom Label
//!
//! `inside_labels(true)` writes each month inside its bar, with the value at the end.
//! @order 7

use gpui::{div, prelude::*, px, svg, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::card::{Card, CardStyle};
use crate::ui::chart::{chart_colors, Chart, ChartKind, ChartSeries, Indicator};
use crate::icons::TRENDING_UP;

pub fn chart_bar_custom_label(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new().style(CardStyle::NewYork)
            .title("Bar Chart - Custom Label")
            .description("January - June 2024")
            .child(
                // The inside labels are the full month names (`LabelList dataKey="month"`);
                // only the hidden axis would have shortened them.
                Chart::new("bar-custom-label", ChartKind::Bar).recharts_ticks(true)
                    .categories(["January", "February", "March", "April", "May", "June"])
                    .series(ChartSeries::new("Desktop", [186.0, 305.0, 237.0, 73.0, 209.0, 214.0]).color(chart_colors(cx.theme())[1]))
                    .horizontal(true)
                    .inside_labels(true)
                    .labels(true)
                    .label_offset(px(8.0))
                    .x_axis(false)
                    .legend(false)
                    .indicator(Indicator::Line)
                    .bar_radius(px(4.0))
                    // `margin={{ right: 16 }}`, which drops Recharts' other 5px sides.
                    .inset_left(px(0.0))
                    .inset_x(px(16.0))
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
