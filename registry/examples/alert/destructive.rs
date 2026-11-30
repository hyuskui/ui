//! Destructive
//!
//! `AlertVariant::Destructive` paints the title, description and icon in the theme's destructive
//! color, for errors.
//! @order 2

use gpui::{div, prelude::*, px};

use crate::ui::alert::{Alert, AlertIcon, AlertVariant};

pub fn alert_destructive() -> impl IntoElement {
    div().w(px(420.0)).child(
        Alert::new("Payment failed")
            .description("Your card was declined. Update your billing details to keep your plan active.")
            .icon(AlertIcon::CircleAlert)
            .variant(AlertVariant::Destructive),
    )
}
