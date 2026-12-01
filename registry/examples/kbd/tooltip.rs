//! Tooltip
//!
//! A tooltip's `shortcut` names the key for the button under it, in a key cap colored for the
//! tooltip's dark surface.
//! @order 3

use gpui::prelude::*;

use crate::ui::button_group::{ButtonGroup, GroupButton};

pub fn kbd_tooltip() -> impl IntoElement {
    ButtonGroup::new("document")
        .child(GroupButton::new("Save").wrap(|button| {
            crate::ui::tooltip::Tooltip::new("save-tip", "Save Changes")
                .shortcut("S")
                .trigger(button)
                .into_any_element()
        }))
        .child(GroupButton::new("Print").wrap(|button| {
            crate::ui::tooltip::Tooltip::new("print-tip", "Print Document")
                .shortcut("Ctrl P")
                .trigger(button)
                .into_any_element()
        }))
}
