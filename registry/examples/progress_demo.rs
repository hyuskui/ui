use gpui::{div, prelude::*, px, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::progress::Progress;

pub fn progress_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let upload = |name: &'static str, percent: f32| {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .text_sm()
                    .child(name)
                    .child(div().text_color(theme.muted_foreground).child(format!("{percent}%"))),
            )
            .child(Progress::new(percent))
    };

    div()
        .flex()
        .flex_col()
        .gap_5()
        .w(px(360.0))
        .child(upload("invoice-2026.pdf", 100.0))
        .child(upload("design-review.fig", 66.0))
        .child(upload("onboarding.mp4", 13.0))
}
