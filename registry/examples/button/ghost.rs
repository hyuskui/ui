//! Ghost
//!
//! No background until hovered. Use it in toolbars and menus where many actions sit together.
//! @order 5

use gpui::prelude::*;

use crate::ui::button::{Button, ButtonVariant};

pub fn button_ghost() -> impl IntoElement {
    Button::new("ghost", "Ghost").variant(ButtonVariant::Ghost)
}
