//! Pie Chart - Donut
//!
//! `inner_radius` cuts a hole in the middle. The total shows there.
//! @order 8

use gpui::{div, prelude::*, px, svg, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::card::{Card, CardStyle};
use crate::ui::chart::{PieChart, Slice};
use crate::icons::TRENDING_UP;

pub fn chart_pie_donut(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new().style(CardStyle::NewYork)
            .title("Pie Chart - Donut")
            .description("January - June 2024")
            .child(
                div().flex().justify_center().child(
                    PieChart::new("pie-donut")
                        .size(px(250.0))
                        .slice(Slice::new("Chrome", 275.0))
                        .slice(Slice::new("Safari", 200.0))
                        .slice(Slice::new("Firefox", 187.0))
                        .slice(Slice::new("Edge", 173.0))
                        .slice(Slice::new("Other", 90.0))
                        // Recharts' `innerRadius={60}` inside its default 96px pie.
                        .inner_radius(0.625)
                        .legend(false)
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
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .font_weight(FontWeight::MEDIUM)
                .child("Trending up by 5.2% this month")
                .child(svg().data(TRENDING_UP).size(px(16.0)).text_color(theme.foreground)),
        )
        .child(div().text_color(theme.muted_foreground).child("Showing total visitors for the last 6 months"))
}
