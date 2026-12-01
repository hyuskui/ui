//! Orientation
//!
//! `vertical()` stacks the controls top to bottom.
//! @order 1

use gpui::{prelude::*, px, svg, App, Window};

use crate::icons::{MINUS, PLUS};
use crate::theme::ActiveTheme;
use crate::ui::button_group::{ButtonGroup, GroupButton};

pub fn button_group_orientation(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fg = cx.theme().foreground;
    let icon = |data: &'static [u8]| svg().data(data).flex_none().size(px(16.0)).text_color(fg);
    ButtonGroup::new("media-controls")
        .vertical()
        .child(GroupButton::new("").icon_only().leading(icon(PLUS)))
        .child(GroupButton::new("").icon_only().leading(icon(MINUS)))
}
