use gpui::{div, prelude::*, px, relative, App, Window};

use crate::theme::ActiveTheme;

/// A horizontal progress bar. `value` is a percentage from 0 to 100; anything outside is clamped.
#[derive(IntoElement)]
pub struct Progress {
    value: f32,
}

impl Progress {
    pub fn new(value: f32) -> Self {
        Self { value }
    }
}

impl RenderOnce for Progress {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        // NaN would otherwise survive `clamp` and reach layout.
        let fraction = if self.value.is_nan() { 0.0 } else { (self.value / 100.0).clamp(0.0, 1.0) };

        div()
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
            )
    }
}
