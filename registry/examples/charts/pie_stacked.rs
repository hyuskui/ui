//! Pie Chart - Stacked
//!
//! `ring` adds a second breakdown around the pie, here mobile around desktop.
//! @order 10

use gpui::{div, prelude::*, px, svg, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::card::Card;
use crate::ui::chart::{PieChart, Slice};

const TRENDING_UP: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M16 7h6v6"/><path d="m22 7-8.5 8.5-5-5L2 17"/></svg>"#;

pub fn chart_pie_stacked(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Fills the preview, so cards in a grid row line up at the top.
    div().size_full().child(
        Card::new()
            .title("Pie Chart - Stacked")
            .description("Desktop inside, mobile around it")
            .child(
                div().flex().justify_center().child(
                    PieChart::new("pie-stacked")
                        .size(px(240.0))
                        .slice(Slice::new("Chrome", 275.0))
                        .slice(Slice::new("Safari", 200.0))
                        .slice(Slice::new("Firefox", 187.0))
                        .slice(Slice::new("Edge", 173.0))
                        .slice(Slice::new("Other", 90.0))
                        .ring([
                            Slice::new("Chrome", 186.0),
                            Slice::new("Safari", 152.0),
                            Slice::new("Firefox", 130.0),
                            Slice::new("Edge", 120.0),
                            Slice::new("Other", 70.0),
                        ])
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
