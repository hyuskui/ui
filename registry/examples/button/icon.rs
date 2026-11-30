//! Icon
//!
//! An icon-only button: pass an empty label, put the icon in `leading` and call `icon_only()`
//! to make it square.
//! @order 8

use gpui::{prelude::*, px, svg, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};

const CIRCLE_ARROW_UP: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="m16 12-4-4-4 4"/><path d="M12 16V8"/></svg>"#;

pub fn button_icon(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    Button::new("upgrade", "")
        .variant(ButtonVariant::Outline)
        .icon_only()
        .leading(
            svg()
                .data(CIRCLE_ARROW_UP)
                .flex_none()
                .size(px(16.0))
                .text_color(cx.theme().foreground),
        )
}
