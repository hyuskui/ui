//! Disabled
//!
//! `disabled(true)` dims the switch and its label and ignores clicks.
//! @order 3

use gpui::{div, prelude::*};

use crate::ui::switch::Switch;

pub fn switch_disabled() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(Switch::new("switch-disabled-off", false).label("Disabled").disabled(true))
        .child(Switch::new("switch-disabled-on", true).label("Disabled and on").disabled(true))
}
