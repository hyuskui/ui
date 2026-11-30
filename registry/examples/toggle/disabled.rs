//! Disabled
//!
//! `disabled(true)` dims the toggle and ignores clicks, whether it is pressed or not.
//! @order 4

use gpui::{div, prelude::*};

use crate::ui::toggle::{Toggle, ToggleVariant};

pub fn toggle_disabled() -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(Toggle::new("toggle-disabled-default", false).disabled(true).child("Disabled"))
        .child(
            Toggle::new("toggle-disabled-outline", true)
                .variant(ToggleVariant::Outline)
                .disabled(true)
                .child("Disabled"),
        )
}
