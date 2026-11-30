//! Link
//!
//! `ButtonVariant::Link` looks like a text link in the primary color and underlines on hover.
//! @order 7

use gpui::prelude::*;

use crate::ui::button::{Button, ButtonVariant};

pub fn button_link() -> impl IntoElement {
    Button::new("link", "Link").variant(ButtonVariant::Link)
}
