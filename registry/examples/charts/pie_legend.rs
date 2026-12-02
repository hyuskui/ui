//! Pie Chart - Legend
//!
//! A legend under the pie names each slice.
//! @order 7

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::card::{Card, CardStyle};
use crate::ui::chart::{PieChart, Slice};

pub fn chart_pie_legend(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new().style(CardStyle::NewYork)
            .title("Pie Chart - Legend")
            .description("January - June 2024")
            .child(
                div().flex().justify_center().child(
                    // shadcn's 300px box, with the legend inside it under the pie.
                    PieChart::new("pie-legend")
                        .size(px(300.0))
                        .slice(Slice::new("Chrome", 275.0))
                        .slice(Slice::new("Safari", 200.0))
                        .slice(Slice::new("Firefox", 187.0))
                        .slice(Slice::new("Edge", 173.0))
                        .slice(Slice::new("Other", 90.0))
                ),
            ),
    )
}
