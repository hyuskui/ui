//! Disabled
//!
//! `disabled(true)` dims the checkbox and its label and ignores clicks.
//! @order 4

use gpui::{div, prelude::*, px};

use crate::ui::checkbox::Checkbox;

pub fn checkbox_disabled() -> impl IntoElement {
    div()
        .w(px(224.))
        .child(Checkbox::new("checkbox-disabled", false).label("Enable notifications").disabled(true))
}
