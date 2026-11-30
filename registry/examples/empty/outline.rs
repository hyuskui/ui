//! Outline
//!
//! `outline(true)` draws a dashed border around the area, the usual look for a drop zone.
//! @order 1

use gpui::{div, prelude::*, px, svg, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::empty::Empty;
use crate::icons::CLOUD;

pub fn empty_outline(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let icon = div()
        .size(px(40.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme.radius)
        .bg(theme.muted)
        .child(svg().data(CLOUD).size(px(24.0)).text_color(theme.foreground));

    div().w(px(440.0)).child(
        Empty::new("Cloud Storage Empty")
            .description("Upload files to your cloud storage to access them anywhere.")
            .media(icon)
            .outline(true)
            .child(
                Button::new("empty-outline-upload", "Upload Files")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm),
            ),
    )
}
