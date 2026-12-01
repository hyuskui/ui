//! Separator
//!
//! `separator()` draws a hairline between two buttons. Filled variants like `Secondary` have no
//! border to share, so the separator marks the seam.
//! @order 4

use gpui::prelude::*;

use crate::ui::button::{ButtonSize, ButtonVariant};
use crate::ui::button_group::{ButtonGroup, GroupButton};

pub fn button_group_separator() -> impl IntoElement {
    ButtonGroup::new("clipboard")
        .variant(ButtonVariant::Secondary)
        .size(ButtonSize::Sm)
        .child(GroupButton::new("Copy"))
        .separator()
        .child(GroupButton::new("Paste"))
}
