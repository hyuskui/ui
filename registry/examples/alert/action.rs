//! Action
//!
//! `action` pins an element, usually a small button, to the alert's top-right corner.
//! @order 3

use gpui::{div, prelude::*, px};

use crate::ui::alert::Alert;
use crate::ui::button::{Button, ButtonSize};

pub fn alert_action() -> impl IntoElement {
    div().w(px(448.0)).child(
        Alert::new("Dark mode is now available")
            .description("Enable it under your profile settings to get started.")
            .action(Button::new("alert-enable", "Enable").size(ButtonSize::Xs)),
    )
}
