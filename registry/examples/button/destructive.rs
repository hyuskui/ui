//! Destructive
//!
//! For actions that delete data or can't be undone.
//! @order 6

use gpui::prelude::*;

use crate::ui::button::{Button, ButtonVariant};

pub fn button_destructive() -> impl IntoElement {
    Button::new("destructive", "Destructive").variant(ButtonVariant::Destructive)
}
