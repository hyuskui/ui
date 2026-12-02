//! Tooltip - Line Indicator
//!
//! `indicator(Indicator::Line)` marks each series with a bar.
//! @order 2

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::card::{Card, CardStyle};
use crate::ui::chart::{Chart, ChartKind, ChartSeries, Indicator};

pub fn chart_tooltip_line_indicator(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new().style(CardStyle::NewYork)
            .title("Tooltip - Line Indicator")
            .description("Tooltip with line indicator.")
            .child(
                Chart::new("tooltip-line-indicator", ChartKind::Bar).recharts_ticks(true)
                    .categories(["Mon", "Tue", "Wed", "Thu", "Fri", "Sat"])
                    .series(ChartSeries::new("Running", [450.0, 380.0, 520.0, 140.0, 600.0, 480.0]))
                    .series(ChartSeries::new("Swimming", [300.0, 420.0, 120.0, 550.0, 350.0, 400.0]))
                    .stacked(true)
                    // `radius={[0, 0, 4, 4]}` under `[4, 4, 0, 0]`, Recharts' 5px sides.
                    .bar_radius_all(px(4.0))
                    .inset_x(px(5.0))
                    // No `CartesianGrid`, and `cursor={false}`.
                    .grid(false)
                    .cursor(false)
                    // The title is the raw `date` field, as `ChartTooltipContent` shows it.
                    .tooltip_title(|day| iso_date(day).into())
                    .indicator(Indicator::Line)
                    // `defaultIndex={1}`.
                    .open_tooltip(1)
                    .y_axis(false)
                    .legend(false),
            ),
    )
}

/// The chart's days are 15–20 July 2024, labeled on the axis by weekday.
fn iso_date(day: &str) -> String {
    let ix = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat"].iter().position(|d| *d == day).unwrap_or(0);
    format!("2024-07-{}", 15 + ix)
}
