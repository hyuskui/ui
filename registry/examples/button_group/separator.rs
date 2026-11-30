//! Separator
//!
//! Outline segments share a border, but filled variants have none, so the group draws a hairline
//! between them. No separate separator element is needed.
//! @order 4

use gpui::prelude::*;

use crate::ui::button::{ButtonSize, ButtonVariant};
use crate::ui::button_group::{ButtonGroup, GroupButton};

pub fn button_group_separator() -> impl IntoElement {
    ButtonGroup::new("clipboard")
        .variant(ButtonVariant::Secondary)
        .size(ButtonSize::Sm)
        .child(GroupButton::new("Copy"))
        .child(GroupButton::new("Paste"))
}
