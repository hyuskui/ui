//! Link
//!
//! A badge that opens a link: give it an `id` and wrap it in a clickable element.
//! @order 4

use gpui::{div, prelude::*, px, svg, App, Window};

use crate::icons::ARROW_UP_RIGHT;
use crate::theme::ActiveTheme;
use crate::ui::badge::Badge;

pub fn badge_link(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fg = cx.theme().primary_foreground;
    // With an `id` the badge darkens on hover, like shadcn's badge rendered as a link.
    div()
        .id("open-link")
        .cursor_pointer()
        .on_click(|_, _, cx| cx.open_url("#link"))
        .child(
            Badge::new("Open Link")
                .id("open-link-badge")
                .trailing(svg().data(ARROW_UP_RIGHT).flex_none().size(px(12.0)).text_color(fg)),
        )
}
