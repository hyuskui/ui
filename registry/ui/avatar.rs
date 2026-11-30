use gpui::{div, img, prelude::*, px, App, FontWeight, Pixels, SharedString, SharedUri, Window};

use crate::theme::ActiveTheme;

/// A round image with initials shown while it loads or when it is missing.
#[derive(IntoElement)]
pub struct Avatar {
    src: Option<SharedUri>,
    fallback: SharedString,
    size: Pixels,
}

impl Avatar {
    pub fn new(fallback: impl Into<SharedString>) -> Self {
        Self {
            src: None,
            fallback: fallback.into(),
            size: px(32.0),
        }
    }

    pub fn src(mut self, src: impl Into<SharedUri>) -> Self {
        self.src = Some(src.into());
        self
    }

    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for Avatar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (bg, fg) = (theme.muted, theme.muted_foreground);
        let initials = self.fallback;
        let fallback = move || {
            // GPUI's overflow_hidden does not clip to rounded corners, so round the fill too.
            div()
                .size_full()
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(bg)
                .text_color(fg)
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .child(initials.clone())
                .into_any_element()
        };

        div()
            .size(self.size)
            .flex_none()
            .rounded_full()
            .overflow_hidden()
            .map(|this| match self.src {
                Some(src) => this.child(img(src).size_full().rounded_full().with_fallback(fallback)),
                None => this.child(fallback()),
            })
    }
}
