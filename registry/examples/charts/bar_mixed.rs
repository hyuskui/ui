//! Bar Chart - Mixed
//!
//! `ChartSeries::colors` gives each bar its own color, one per browser.
//! @order 8

use gpui::{div, prelude::*, px, svg, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::card::Card;
use crate::ui::chart::{chart_colors, Chart, ChartKind, ChartSeries};

const TRENDING_UP: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M16 7h6v6"/><path d="m22 7-8.5 8.5-5-5L2 17"/></svg>"#;

pub fn chart_bar_mixed(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let colors = chart_colors(cx.theme());
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new()
            .title("Bar Chart - Mixed")
            .description("January - June 2024")
            .child(
                Chart::new("bar-mixed", ChartKind::Bar)
                    .categories(["Chrome", "Safari", "Firefox", "Edge", "Other"])
                    .series(ChartSeries::new("Visitors", [275.0, 200.0, 187.0, 173.0, 90.0]).colors(colors))
                    .horizontal(true)
                    .x_axis(false)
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
