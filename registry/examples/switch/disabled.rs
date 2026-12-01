//! Disabled
//!
//! `disabled(true)` dims the switch and its label and ignores clicks.
//! @order 3

use gpui::prelude::*;

use crate::ui::switch::Switch;

pub fn switch_disabled() -> impl IntoElement {
    Switch::new("switch-disabled", false).label("Disabled").disabled(true)
}
