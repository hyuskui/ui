//! Destructive
//!
//! `AlertVariant::Destructive` paints the title, description and icon in the theme's destructive
//! color, for errors.
//! @order 2

use gpui::{div, prelude::*, px};

use crate::ui::alert::{Alert, AlertIcon, AlertVariant};

pub fn alert_destructive() -> impl IntoElement {
    div().w(px(448.0)).child(
        Alert::new("Payment failed")
            .description("Your payment could not be processed. Please check your payment method and try again.")
            .icon(AlertIcon::CircleAlert)
            .variant(AlertVariant::Destructive),
    )
}
