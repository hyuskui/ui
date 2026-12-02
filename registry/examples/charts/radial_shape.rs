//! Radial Chart - Shape
//!
//! `max` sets what a full circle stands for, so one bar can show progress.
//! @order 5

use gpui::{div, prelude::*, px, svg, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::card::{Card, CardStyle};
use crate::ui::chart::{chart_colors, RadialChart, Slice};
use crate::icons::TRENDING_UP;

pub fn chart_radial_shape(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new().style(CardStyle::NewYork)
            .title("Radial Chart - Shape")
            .description("January - June 2024")
            .child(
                RadialChart::new("radial-shape")
                    .size(px(250.0))
                    .bar(Slice::new("Safari", 1260.0).color(chart_colors(cx.theme())[1]))
                    .angles(0.0, 100.0)
                    .radii(px(65.0), px(95.0))
                    .backdrop(px(74.0), px(86.0))
                    .track(true)
                    .center("1,260", "Visitors"),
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
