//! Disabled
//!
//! `disabled(true)` dims the checkbox and its label and ignores clicks.
//! @order 3

use gpui::{div, prelude::*};

use crate::ui::checkbox::Checkbox;

pub fn checkbox_disabled() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(Checkbox::new("checkbox-disabled-off", false).label("Enable notifications").disabled(true))
        .child(Checkbox::new("checkbox-disabled-on", true).label("Enable notifications").disabled(true))
}
