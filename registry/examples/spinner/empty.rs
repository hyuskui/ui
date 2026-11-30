//! Empty
//!
//! A spinner as the `Empty` state's media while a request is being processed, with a way to
//! cancel it.
//! @order 6

use gpui::{div, prelude::*, px};

use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::empty::Empty;
use crate::ui::spinner::{Spinner, SpinnerSize};

pub fn spinner_empty() -> impl IntoElement {
    div().w(px(400.0)).child(
        Empty::new("Processing your request")
            .description("Please wait while we process your request. Do not refresh the page.")
            .media(Spinner::new().size(SpinnerSize::Lg))
            .outline(true)
            .child(
                Button::new("cancel", "Cancel")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm),
            ),
    )
}
