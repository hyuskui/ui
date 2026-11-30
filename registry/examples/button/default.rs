//! Default
//!
//! The primary action on a page. `ButtonVariant::Default` is what `Button::new` uses.
//! @order 2

use gpui::prelude::*;

use crate::ui::button::{Button, ButtonVariant};

pub fn button_default() -> impl IntoElement {
    Button::new("default", "Button").variant(ButtonVariant::Default)
}
