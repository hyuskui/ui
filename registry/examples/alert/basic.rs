//! Basic
//!
//! An alert with an icon, a title and a description.
//! @order 1

use gpui::{div, prelude::*, px};

use crate::ui::alert::{Alert, AlertIcon};

pub fn alert_basic() -> impl IntoElement {
    div().w(px(448.0)).child(
        Alert::new("Account updated successfully")
            .description("Your profile information has been saved. Changes will be reflected immediately.")
            .icon(AlertIcon::CircleCheck),
    )
}
