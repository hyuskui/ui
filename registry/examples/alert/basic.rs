//! Basic
//!
//! An alert with an icon, a title and a description.
//! @order 1

use gpui::{div, prelude::*, px};

use crate::ui::alert::{Alert, AlertIcon};

pub fn alert_basic() -> impl IntoElement {
    div().w(px(420.0)).child(
        Alert::new("Account updated successfully")
            .description("Your profile changes have been saved and are now visible to your team.")
            .icon(AlertIcon::CircleCheck),
    )
}
