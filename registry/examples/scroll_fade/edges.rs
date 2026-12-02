//! Edge Fades
//!
//! `only()` fades a single edge, like `scroll-fade-t` and `scroll-fade-b`: here the top fades
//! once you scroll, and the bottom until you reach the end.
//! @order 2

use gpui::{div, prelude::*, px, App, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::scroll_fade::{FadeEdge, ScrollFade};

const TASKS: [&str; 6] = [
    "Inbox triage",
    "Design review",
    "API contract",
    "QA pass",
    "Launch notes",
    "Metrics follow-up",
];

pub fn scroll_fade_edges(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let (border, muted) = (theme.border, theme.muted_foreground);
    let list = |id: &'static str, edge: FadeEdge, label: &'static str| {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().text_xs().text_color(muted).child(SharedString::from(label)))
            .child(
                ScrollFade::new(id)
                    .only(edge)
                    .w(px(176.0))
                    .h(px(144.0))
                    .rounded(px(12.0))
                    .border_1()
                    .border_color(border)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .p_1()
                            .text_sm()
                            .children(TASKS.map(|task| div().px_3().py_2().rounded(px(8.0)).child(task))),
                    ),
            )
    };

    div()
        .flex()
        .gap_4()
        .child(list("top", FadeEdge::Top, "only(FadeEdge::Top)"))
        .child(list("bottom", FadeEdge::Bottom, "only(FadeEdge::Bottom)"))
}
