//! Radar Chart - Radius Axis
//!
//! `radius_axis(true)` labels the rings along a spoke; `angle_axis(false)` drops the month names.
//! @order 14

use gpui::{div, prelude::*, px, svg, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::card::{Card, CardStyle};
use crate::ui::chart::{ChartSeries, RadarChart};
use crate::icons::TRENDING_UP;

pub fn chart_radar_radius(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new().style(CardStyle::NewYork)
            .title("Radar Chart - Radius Axis")
            .description("Showing total visitors for the last 6 months")
            .child(
                // Room for its header's `pb-4`, which shadcn's card adds around the chart.
                div()
                    .pt(px(16.0))
                    .child(
                        RadarChart::new("radar-radius")
                            .categories(["January", "February", "March", "April", "May", "June"])
                            .series(ChartSeries::new("Desktop", [186.0, 305.0, 237.0, 73.0, 209.0, 214.0]))
                            .series(ChartSeries::new("Mobile", [80.0, 200.0, 120.0, 190.0, 130.0, 140.0]))
                            .angle_axis(false)
                            .radius_axis(true)
                            .legend(false),
                    ),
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
        // `CardFooter` is `items-center`, so its column centres.
        .w_full()
        .items_center()
        .gap(px(8.0))
        .text_sm()
        // Both lines are `leading-none`.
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
