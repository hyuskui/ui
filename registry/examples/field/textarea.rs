//! Textarea
//!
//! A multi-line `Textarea` in a `Field`.
//! @order 2

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::field::Field;
use crate::ui::textarea::Textarea;

pub fn field_textarea(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let feedback = window.use_keyed_state("field-textarea-feedback", cx, |_, cx| {
        Textarea::new(cx).placeholder("Your feedback helps us improve...")
    });

    div().w(px(360.)).child(
        Field::new()
            .label("Feedback")
            .description("Share your thoughts about our service.")
            .child(feedback),
    )
}
