//! Button Group
//!
//! To join related buttons into one control, use `ButtonGroup` from the Button Group component.
//! @order 12

use gpui::prelude::*;

use crate::ui::button_group::{ButtonGroup, GroupButton};

pub fn button_button_group() -> impl IntoElement {
    ButtonGroup::new("message-actions")
        .child(GroupButton::new("Archive"))
        .child(GroupButton::new("Report"))
        .child(GroupButton::new("Snooze"))
}
