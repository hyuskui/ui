use gpui::{div, prelude::*, px};

use crate::ui::alert::{Alert, AlertIcon, AlertVariant};

pub fn alert_demo() -> impl IntoElement {
    div()
        .w(px(420.0))
        .flex()
        .flex_col()
        .gap_4()
        .child(
            Alert::new("Success! Your changes have been saved")
                .description("This is an alert with icon, title and description.")
                .icon(AlertIcon::CircleCheck),
        )
        .child(Alert::new("This alert has a title and an icon. No description.").icon(AlertIcon::Info))
        .child(
            Alert::new("Unable to process your payment.")
                .description("Please verify your billing information and try again.")
                .icon(AlertIcon::CircleAlert)
                .variant(AlertVariant::Destructive),
        )
}
