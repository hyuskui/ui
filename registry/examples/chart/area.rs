//! Area
//!
//! `ChartKind::Area` fills the space under each line. `format` sets how values read on the
//! axis and in the tooltip.
//! @order 2

use gpui::{div, prelude::*, px, SharedString};

use crate::ui::chart::{Chart, ChartKind, ChartSeries};

pub fn chart_area() -> impl IntoElement {
    div().w(px(560.0)).child(
        Chart::new("revenue-area", ChartKind::Area)
            .categories(["Jan", "Feb", "Mar", "Apr", "May", "Jun"])
            .series(ChartSeries::new("Revenue", [4.2, 5.8, 5.1, 7.4, 6.9, 8.6]))
            .format(|value| SharedString::from(format!("${value}k"))),
    )
}
