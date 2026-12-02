use gpui::{div, prelude::*, px, relative, App, Hsla, SharedString, Window};

use crate::ios::kit::{is_dark, system, text};
use crate::theme::ActiveTheme;

/// UIProgressView: a 4pt bar filled to `value` (0 to 1), with an optional label above and the
/// percentage beside it.
#[derive(IntoElement)]
pub struct ProgressView {
    value: f32,
    label: Option<SharedString>,
    show_percent: bool,
    tint: Option<Hsla>,
}

impl ProgressView {
    pub fn new(value: f32) -> Self {
        Self { value, label: None, show_percent: false, tint: None }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Shows the value as a percentage on the right of the label.
    pub fn show_percent(mut self, show: bool) -> Self {
        self.show_percent = show;
        self
    }

    pub fn tint(mut self, color: impl Into<Hsla>) -> Self {
        self.tint = Some(color.into());
        self
    }
}

impl RenderOnce for ProgressView {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let value = self.value.clamp(0.0, 1.0);
        let rest = theme.foreground.opacity(if is_dark(theme) { 0.2 } else { 0.12 });
        let tint = self.tint.unwrap_or_else(system::blue);
        let heading = self.label.is_some() || self.show_percent;

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .when(heading, |this| {
                this.child(
                    div()
                        .flex()
                        .justify_between()
                        .text_size(px(text::SUBHEADLINE))
                        .child(div().text_color(theme.foreground).children(self.label))
                        .when(self.show_percent, |this| {
                            this.child(
                                div()
                                    .text_color(theme.muted_foreground)
                                    .child(format!("{}%", (value * 100.0).round() as i32)),
                            )
                        }),
                )
            })
            .child(
                div()
                    .w_full()
                    .h(px(4.0))
                    .rounded_full()
                    .overflow_hidden()
                    .bg(rest)
                    .child(div().h_full().w(relative(value)).rounded_full().bg(tint)),
            )
    }
}
