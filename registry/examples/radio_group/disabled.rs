//! Disabled
//!
//! `disabled(true)` on the group dims every option and ignores clicks. Use `disabled_option`
//! to turn off a single option instead.
//! @order 4

use gpui::prelude::*;

use crate::ui::radio_group::RadioGroup;

pub fn radio_group_disabled() -> impl IntoElement {
    RadioGroup::new("radio-group-disabled", Some(0))
        .option("Default")
        .option("Comfortable")
        .option("Compact")
        .disabled(true)
}
