use gpui::{div, prelude::*, px};

use crate::ui::alert::{Alert, AlertIcon};

pub fn alert_demo() -> impl IntoElement {
    div()
        .w_full().max_w(px(448.0))
        .flex()
        .flex_col()
        .gap_4()
        .child(
            Alert::new("Payment successful")
                .description(
                    "Your payment of $29.99 has been processed. A receipt has been sent to your email address.",
                )
                .icon(AlertIcon::CircleCheck),
        )
        .child(
            Alert::new("New feature available")
                .description("We've added dark mode support. You can enable it in your account settings.")
                .icon(AlertIcon::Info),
        )
}
