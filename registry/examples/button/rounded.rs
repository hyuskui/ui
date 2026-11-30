//! Rounded
//!
//! `rounded_full()` gives the button pill-shaped ends. With `icon_only()` it makes a circle.
//! @order 10

use gpui::{div, prelude::*, px, svg, App, Hsla, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::icons::ARROW_UP;

pub fn button_rounded(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let arrow = |color: Hsla| svg().data(ARROW_UP).flex_none().size(px(16.0)).text_color(color);
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            Button::new("get-started", "Get Started")
                .rounded_full()
                .trailing(arrow(theme.primary_foreground)),
        )
        .child(
            Button::new("scroll-up", "")
                .variant(ButtonVariant::Outline)
                .rounded_full()
                .icon_only()
                .leading(arrow(theme.foreground)),
        )
}
