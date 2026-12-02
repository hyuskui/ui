//! Pie Chart - Stacked
//!
//! `ring` adds a second breakdown around the pie, here mobile around desktop.
//! @order 11

use gpui::{div, prelude::*, px, svg, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::card::{Card, CardStyle};
use crate::ui::chart::{PieChart, Slice};
use crate::icons::TRENDING_UP;

pub fn chart_pie_stacked(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new().style(CardStyle::NewYork)
            .title("Pie Chart - Stacked")
            .description("January - June 2024")
            .child(
                div().flex().justify_center().child(
                    PieChart::new("pie-stacked")
                        .size(px(250.0))
                        // Desktop inside, mobile in a ring around it, a month per slice.
                        .slice(Slice::new("January", 186.0))
                        .slice(Slice::new("February", 305.0))
                        .slice(Slice::new("March", 237.0))
                        .slice(Slice::new("April", 173.0))
                        .slice(Slice::new("May", 209.0))
                        .ring([
                            Slice::new("January", 80.0),
                            Slice::new("February", 200.0),
                            Slice::new("March", 120.0),
                            Slice::new("April", 190.0),
                            Slice::new("May", 130.0),
                        ])
                        .pie_radius(px(60.0))
                        .ring_radii(px(70.0), px(90.0))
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
