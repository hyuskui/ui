//! Area Chart - Step
//!
//! `Curve::Step` holds each value until halfway to the next, for values that change at a moment.
//! @order 4

use gpui::{div, prelude::*, px, svg, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::card::{Card, CardStyle};
use crate::ui::chart::{{Chart, ChartKind, ChartSeries, Curve}};
use crate::icons::TRENDING_UP;

pub fn chart_area_step(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new().style(CardStyle::NewYork)
            .title("Area Chart - Step")
            .description("Showing total visitors for the last 6 months")
            .child(
                Chart::new("area-step", ChartKind::Area).recharts_ticks(true)
                    // shadcn sets `margin={{ left, right }}`, which zeroes Recharts' 5px above and below.
                    .margin_top(px(0.0))
                    .margin_bottom(px(0.0))
                    .categories(["Jan", "Feb", "Mar", "Apr", "May", "Jun"])
                    .series(ChartSeries::new("Desktop", [186.0, 305.0, 237.0, 73.0, 209.0, 214.0]))
                    .curve(Curve::Step)
                    .y_axis(false)
                    .legend(false)
                    .tooltip_label(false),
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
        .gap(px(8.0))
        .text_sm()
        // `leading-none`: 14px lines.
        .line_height(px(14.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .font_weight(FontWeight::MEDIUM)
                .child("Trending up by 5.2% this month")
                .child(svg().data(TRENDING_UP).size(px(16.0)).text_color(theme.foreground)),
        )
        .child(div().text_color(theme.muted_foreground).child("January - June 2024"))
}
