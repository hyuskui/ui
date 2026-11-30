//! Nested
//!
//! Put several groups in a row with a gap between them to build a toolbar of related clusters.
//! @order 3

use gpui::{div, prelude::*, px, svg, App, Hsla, Svg, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::ButtonSize;
use crate::ui::button_group::{ButtonGroup, GroupButton};
use crate::icons::{AUDIO_LINES, PLUS};

pub fn button_group_nested(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fg = cx.theme().foreground;
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            ButtonGroup::new("pages")
                .size(ButtonSize::Sm)
                .child(GroupButton::new("1"))
                .child(GroupButton::new("2"))
                .child(GroupButton::new("3")),
        )
        .child(
            ButtonGroup::new("tools")
                .size(ButtonSize::Sm)
                .child(GroupButton::new("").icon_only().leading(icon(PLUS, fg)))
                .child(GroupButton::new("").icon_only().leading(icon(AUDIO_LINES, fg))),
        )
}

fn icon(data: &'static [u8], color: Hsla) -> Svg {
    svg().data(data).flex_none().size(px(16.0)).text_color(color)
}
