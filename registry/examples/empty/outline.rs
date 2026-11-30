//! Outline
//!
//! `outline(true)` draws a dashed border around the area, the usual look for a drop zone.
//! @order 1

use gpui::{div, prelude::*, px, svg, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::empty::Empty;

// Lucide's cloud. GPUI paints SVGs as a mask tinted with the text color.
const CLOUD: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M17.5 19H9a7 7 0 1 1 6.71-9h1.79a4.5 4.5 0 1 1 0 9Z"/></svg>"#;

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
