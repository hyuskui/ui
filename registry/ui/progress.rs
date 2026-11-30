use gpui::{div, prelude::*, px, relative, App, FontWeight, SharedString, Window};

use crate::theme::ActiveTheme;

/// A horizontal progress bar. `value` is a percentage from 0 to 100; anything outside is clamped.
#[derive(IntoElement)]
pub struct Progress {
    value: f32,
    label: Option<SharedString>,
    show_value: bool,
}

impl Progress {
    pub fn new(value: f32) -> Self {
        Self {
            value,
            label: None,
            show_value: false,
        }
    }

    /// A caption above the bar, at its left, such as "Upload progress".
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Shows the value as a whole percentage above the bar, at its right.
    pub fn show_value(mut self, show_value: bool) -> Self {
        self.show_value = show_value;
        self
    }
}

impl RenderOnce for Progress {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        // NaN would otherwise survive `clamp` and reach layout.
        let fraction = if self.value.is_nan() { 0.0 } else { (self.value / 100.0).clamp(0.0, 1.0) };

        let bar = div()
            .relative()
            .w_full()
            .h(px(8.0))
            .rounded_full()
            .overflow_hidden()
            .bg(theme.primary.opacity(0.2))
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .bottom_0()
                    .w(relative(fraction))
                    .rounded_full()
                    .bg(theme.primary),
            );

        if self.label.is_none() && !self.show_value {
            return bar.into_any_element();
        }

        let percent = format!("{}%", (fraction * 100.0).round());
        div()
            .flex()
            .flex_col()
            .gap_3()
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .text_sm()
                    .child(div().font_weight(FontWeight::MEDIUM).children(self.label))
                    .when(self.show_value, |this| {
                        this.child(div().text_color(theme.muted_foreground).child(percent))
                    }),
            )
            .child(bar)
            .into_any_element()
    }
}
