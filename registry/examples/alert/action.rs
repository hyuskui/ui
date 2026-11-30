//! Action
//!
//! `action` pins an element, usually a small button, to the alert's top-right corner.
//! @order 3

use gpui::{div, prelude::*, px};

use crate::ui::alert::{Alert, AlertIcon};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};

pub fn alert_action() -> impl IntoElement {
    div().w(px(460.0)).child(
        Alert::new("Dark mode is now available")
            .description("Turn it on in your appearance settings, or follow your system theme.")
            .icon(AlertIcon::Info)
            .action(
                Button::new("alert-enable", "Enable")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm),
            ),
    )
}
