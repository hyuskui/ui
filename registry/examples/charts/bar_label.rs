//! Bar Chart - Label
//!
//! `labels(true)` writes each value above its bar.
//! @order 6

use gpui::{div, prelude::*, px, svg, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::card::{Card, CardStyle};
use crate::ui::chart::{Chart, ChartKind, ChartSeries};
use crate::icons::TRENDING_UP;

pub fn chart_bar_label(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new().style(CardStyle::NewYork)
            .title("Bar Chart - Label")
            .description("January - June 2024")
            .child(
                Chart::new("bar-label", ChartKind::Bar).recharts_ticks(true)
                    .categories(["Jan", "Feb", "Mar", "Apr", "May", "Jun"])
                    .series(ChartSeries::new("Desktop", [186.0, 305.0, 237.0, 73.0, 209.0, 214.0]))
                    .labels(true)
                    // `<LabelList position="top" offset={12} />`.
                    .label_offset(px(12.0))
                    .y_axis(false)
                    .legend(false)
                    .tooltip_label(false)
                    .bar_radius_all(px(8.0))
                    // `margin={{ top: 20 }}`, which also drops Recharts' 5px sides.
                    .margin_top(px(20.0))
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
