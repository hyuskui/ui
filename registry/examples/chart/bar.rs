//! Bar Chart
//!
//! Two series as bars, with nothing else yet: no grid, axis, tooltip or legend.
//! @order 1
//! @height 320

use gpui::{div, prelude::*, px, rgb, SharedString};

use crate::ui::chart::{Chart, ChartKind, ChartSeries};

const MONTHS: [&str; 6] = ["January", "February", "March", "April", "May", "June"];

pub fn chart_bar() -> impl IntoElement {
    // `aspect-video` at the docs column's width, inside Recharts' default 5px margin.
    div().w(px(509.0)).h(px(286.0)).px(px(5.0)).pt(px(5.0)).pb(px(5.0)).child(
        Chart::new("chart-bar", ChartKind::Bar)
            // `tickFormatter={(value) => value.slice(0, 3)}`; the tooltip keeps the full name.
            .categories(MONTHS.iter().map(|month| SharedString::from(&month[..3])))
            .series(ChartSeries::new("Desktop", [186.0, 305.0, 237.0, 73.0, 209.0, 214.0]).color(rgb(0x2563eb).into()))
            .series(ChartSeries::new("Mobile", [80.0, 200.0, 120.0, 190.0, 130.0, 140.0]).color(rgb(0x60a5fa).into()))
            .tooltip_title(|month| SharedString::from(*MONTHS.iter().find(|full| full.starts_with(month.as_ref())).unwrap_or(&"")))
            .recharts_ticks(true)
            .y_axis(false)
            .grid(false)
            .x_axis(false)
            .tooltip(false)
            .legend(false)
            .height(px(276.0)),
    )
}
