//! Orientation
//!
//! `vertical()` stacks the segments top to bottom, as in this pair of zoom controls.
//! @order 1

use gpui::{prelude::*, px, svg, App, Hsla, Svg, Window};

use crate::theme::ActiveTheme;
use crate::ui::button_group::{ButtonGroup, GroupButton};
use crate::icons::{MINUS, PLUS};

pub fn button_group_orientation(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fg = cx.theme().foreground;
    ButtonGroup::new("zoom")
        .vertical()
        .child(GroupButton::new("").icon_only().leading(icon(PLUS, fg)))
        .child(GroupButton::new("").icon_only().leading(icon(MINUS, fg)))
}

fn icon(data: &'static [u8], color: Hsla) -> Svg {
    svg().data(data).flex_none().size(px(16.0)).text_color(color)
}
