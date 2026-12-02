//! Bar Chart - Active
//!
//! `active(2)` outlines one bar, here Firefox, with a dashed border.
//! @order 9

use gpui::{div, prelude::*, px, svg, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::card::{Card, CardStyle};
use crate::ui::chart::{chart_colors, Chart, ChartKind, ChartSeries};
use crate::icons::TRENDING_UP;

pub fn chart_bar_active(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let colors = chart_colors(cx.theme());
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new().style(CardStyle::NewYork)
            .title("Bar Chart - Active")
            .description("January - June 2024")
            .child(
                Chart::new("bar-active", ChartKind::Bar).recharts_ticks(true)
                    .categories(["Chrome", "Safari", "Firefox", "Edge", "Other"])
                    .series(ChartSeries::new("Visitors", [187.0, 200.0, 275.0, 173.0, 90.0]).colors(colors))
                    .active(2)
                    .y_axis(false)
                    .legend(false)
                    .tooltip_label(false)
                    .bar_radius_all(px(8.0))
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
