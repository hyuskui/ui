//! Secondary
//!
//! A muted filled button for actions that matter less than the primary one.
//! @order 4

use gpui::prelude::*;

use crate::ui::button::{Button, ButtonVariant};

pub fn button_secondary() -> impl IntoElement {
    Button::new("secondary", "Secondary").variant(ButtonVariant::Secondary)
}
