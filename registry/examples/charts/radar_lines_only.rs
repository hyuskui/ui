//! Radar Chart - Lines Only
//!
//! `fill(false)` draws only each series' outline, and `spokes(false)` leaves only the rings.
//! @order 3

use gpui::{div, prelude::*, px, svg, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::card::{Card, CardStyle};
use crate::ui::chart::{ChartSeries, RadarChart};
use crate::icons::TRENDING_UP;

pub fn chart_radar_lines_only(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new().style(CardStyle::NewYork)
            .title("Radar Chart - Lines Only")
            .description("Showing total visitors for the last 6 months")
            .child(
                // Room for its header's `pb-4`, which shadcn's card adds around the chart.
                div()
                    .pt(px(16.0))
                    .child(
                        RadarChart::new("radar-lines-only")
                            .categories(["January", "February", "March", "April", "May", "June"])
                            .series(ChartSeries::new("Desktop", [186.0, 185.0, 207.0, 173.0, 160.0, 174.0]))
                            .series(ChartSeries::new("Mobile", [160.0, 170.0, 180.0, 160.0, 190.0, 204.0]))
                            .fill(false)
                            // `<PolarGrid radialLines={false} />`: rings only.
                            .spokes(false)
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
