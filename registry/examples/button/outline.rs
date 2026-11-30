//! Outline
//!
//! A bordered button on the page background, for secondary actions next to a primary one.
//! @order 3

use gpui::prelude::*;

use crate::ui::button::{Button, ButtonVariant};

pub fn button_outline() -> impl IntoElement {
    Button::new("outline", "Outline").variant(ButtonVariant::Outline)
}
