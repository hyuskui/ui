use gpui::{div, prelude::*, px, App, FontWeight, SharedString, Window};

use crate::theme::ActiveTheme;

/// A keyboard key hint, e.g. `Kbd::new("Ctrl")`.
#[derive(IntoElement)]
pub struct Kbd {
    keys: SharedString,
}

impl Kbd {
    pub fn new(keys: impl Into<SharedString>) -> Self {
        Self { keys: keys.into() }
    }
}

impl RenderOnce for Kbd {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .flex()
            .items_center()
            .h(px(20.0))
            .px(px(6.0))
            .rounded(px(4.0))
            .border_1()
            .border_color(theme.border)
            .bg(theme.muted)
            .text_color(theme.muted_foreground)
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .child(self.keys)
    }
}
