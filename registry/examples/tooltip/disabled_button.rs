//! Disabled Button
//!
//! The tooltip tracks hover on its own wrapper, so a disabled trigger still shows it. On the web
//! you'd wrap the button in a `span`; here no wrapper is needed.
//! @order 3
//! @height 288

use gpui::prelude::*;

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::tooltip::Tooltip;

pub fn tooltip_disabled_button() -> impl IntoElement {
    Tooltip::new("tooltip-disabled", "This feature is currently unavailable").trigger(
        Button::new("tooltip-disabled-trigger", "Disabled")
            .variant(ButtonVariant::Outline)
            .disabled(true),
    )
}
