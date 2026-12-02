//! Activity Indicator
//!
//! The medium spinner inline with a label, and the large one alone on a loading screen.
//! @order 15

use gpui::{div, prelude::*, px, Context, Window};

use crate::ios::activity_indicator::{ActivityIndicator, ActivitySize};
use crate::ios::kit::text;
use crate::theme::ActiveTheme;

#[derive(Default)]
pub struct Loading;

impl Render for Loading {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(40.0))
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(12.0))
                    .child(ActivityIndicator::new().size(ActivitySize::Large))
                    .child(div().text_size(px(text::BODY)).child("Loading your library…")),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .text_size(px(text::FOOTNOTE))
                    .text_color(theme.muted_foreground)
                    .child(ActivityIndicator::new())
                    .child("Syncing"),
            )
    }
}
