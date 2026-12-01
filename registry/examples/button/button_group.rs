//! Button Group
//!
//! To join related buttons into one control, use `ButtonGroup` from the Button Group component.
//! @order 12

use gpui::{prelude::*, px, svg, App, Window};

use crate::icons::{ARROW_LEFT, ELLIPSIS};
use crate::theme::ActiveTheme;
use crate::ui::button_group::{ButtonGroup, GroupButton};

pub fn button_button_group(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fg = cx.theme().foreground;
    let icon = |data: &'static [u8]| svg().data(data).flex_none().size(px(16.0)).text_color(fg);
    ButtonGroup::new("message-actions")
        .group(ButtonGroup::new("back").child(GroupButton::new("").icon_only().leading(icon(ARROW_LEFT))))
        .group(
            ButtonGroup::new("triage")
                .child(GroupButton::new("Archive"))
                .child(GroupButton::new("Report")),
        )
        .group(
            ButtonGroup::new("snooze")
                .child(GroupButton::new("Snooze"))
                .child(GroupButton::new("").icon_only().leading(icon(ELLIPSIS))),
        )
}
