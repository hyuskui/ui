//! Tooltip - Custom label
//!
//! `tooltip_title` can replace the category with a fixed label, like `labelKey`.
//! @order 4

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::card::{Card, CardStyle};
use crate::ui::chart::{Chart, ChartKind, ChartSeries, Indicator};

pub fn chart_tooltip_custom_label(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new().style(CardStyle::NewYork)
            .title("Tooltip - Custom label")
            .description("Tooltip with custom label from chartConfig.")
            .child(
                Chart::new("tooltip-custom-label", ChartKind::Bar).recharts_ticks(true)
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
                    .indicator(Indicator::Line)
                    // `labelKey="activities"`: the title is that config entry's label.
                    .tooltip_title(|_| "Activities".into())
                    // `defaultIndex={1}`.
                    .open_tooltip(1)
                    .y_axis(false)
                    .legend(false),
            ),
    )
}
