use gpui::{div, prelude::*, px};

use crate::ui::chart::{Chart, ChartKind, ChartSeries};

pub fn chart_demo() -> impl IntoElement {
    div().w(px(560.0)).child(
        Chart::new("visitors", ChartKind::Bar)
            .categories(["January", "February", "March", "April", "May", "June"])
            .series(ChartSeries::new("Desktop", [186.0, 305.0, 237.0, 73.0, 209.0, 214.0]))
            .series(ChartSeries::new("Mobile", [80.0, 200.0, 120.0, 190.0, 130.0, 140.0])),
    )
}
