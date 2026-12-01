//! Background
//!
//! `background` fills the area to set it apart from the page, here the muted color at 30%.
//! @order 2

use gpui::{div, prelude::*, px, svg, App, Window};

use crate::icons::{REFRESH_CCW, TABLER_BELL};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::empty::Empty;

pub fn empty_background(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    div().w(px(638.0)).h(px(384.0)).flex().flex_col().child(
        Empty::new("No Notifications")
            .description("You're all caught up. New notifications will appear here.")
            // max-w-xs
            .description_width(px(320.0))
            .description_pretty()
            .icon(TABLER_BELL)
            .background(theme.muted.opacity(0.3))
            .child(
                Button::new("empty-background-refresh", "Refresh")
                    .variant(ButtonVariant::Outline)
                    .leading(svg().data(REFRESH_CCW).size(px(16.0)).text_color(theme.foreground)),
            ),
    )
}
