//! Tooltip - Label Formatter
//!
//! `tooltip_title` rewrites the title, here adding the month and year to the day.
//! @order 5

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::card::{Card, CardStyle};
use crate::ui::chart::{Chart, ChartKind, ChartSeries};

pub fn chart_tooltip_label_formatter(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new().style(CardStyle::NewYork)
            .title("Tooltip - Label Formatter")
            .description("Tooltip with label formatter.")
            .child(
                Chart::new("tooltip-label-formatter", ChartKind::Bar).recharts_ticks(true)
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
                    // `labelFormatter` writes the date long: "July 16, 2024".
                    .tooltip_title(|day| long_date(day).into())
                    // `defaultIndex={1}`.
                    .open_tooltip(1)
                    .y_axis(false)
                    .legend(false),
            ),
    )
}

/// The chart's days are 15–20 July 2024, labeled on the axis by weekday.
fn long_date(day: &str) -> String {
    let ix = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat"].iter().position(|d| *d == day).unwrap_or(0);
    format!("July {}, 2024", 15 + ix)
}
