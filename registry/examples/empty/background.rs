//! Background
//!
//! Wrap the empty state in a rounded container with a solid or gradient fill to set it apart
//! from the page.
//! @order 2

use gpui::{div, linear_color_stop, linear_gradient, prelude::*, px, svg, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::empty::Empty;
use crate::icons::BELL;

pub fn empty_background(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let icon = div()
        .size(px(40.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme.radius)
        .bg(theme.background)
        .border_1()
        .border_color(theme.border)
        .child(svg().data(BELL).size(px(24.0)).text_color(theme.foreground));

    div()
        .w(px(440.0))
        .rounded(theme.radius * 1.5)
        .bg(linear_gradient(
            180.0,
            linear_color_stop(theme.muted.opacity(0.6), 0.0),
            linear_color_stop(theme.background, 1.0),
        ))
        .child(
            Empty::new("No Notifications")
                .description("You're all caught up. New notifications will appear here.")
                .media(icon)
                .child(
                    Button::new("empty-background-refresh", "Refresh")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm),
                ),
        )
}
