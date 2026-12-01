//! Icon
//!
//! An icon-only button: pass an empty label, put the icon in `leading` and call `icon_only()`
//! to make it square.
//! @order 8

use gpui::{prelude::*, px, svg, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::icons::CIRCLE_FADING_ARROW_UP;

pub fn button_icon(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    Button::new("upgrade", "")
        .variant(ButtonVariant::Outline)
        .icon_only()
        .leading(
            svg()
                .data(CIRCLE_FADING_ARROW_UP)
                .flex_none()
                .size(px(16.0))
                .text_color(cx.theme().foreground),
        )
}
