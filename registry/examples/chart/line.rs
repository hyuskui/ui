//! Line
//!
//! `ChartKind::Line` draws a smooth line per series. Hover to see every value for a month.
//! @order 1

use gpui::{div, prelude::*, px};

use crate::ui::chart::{Chart, ChartKind, ChartSeries};

pub fn chart_line() -> impl IntoElement {
    div().w(px(560.0)).child(
        Chart::new("visitors-line", ChartKind::Line)
            .categories(["January", "February", "March", "April", "May", "June"])
            .series(ChartSeries::new("Desktop", [186.0, 305.0, 237.0, 73.0, 209.0, 214.0]))
            .series(ChartSeries::new("Mobile", [80.0, 200.0, 120.0, 190.0, 130.0, 140.0])),
    )
}
