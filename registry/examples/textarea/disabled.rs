//! Disabled
//!
//! `disabled(true)` dims the textarea and ignores focus and typing. Pass the same flag to the
//! `Field` to dim its label.
//! @order 2

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::field::Field;
use crate::ui::textarea::Textarea;

pub fn textarea_disabled(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let message = window.use_keyed_state("textarea-disabled-message", cx, |_, cx| {
        Textarea::new(cx)
            .placeholder("Type your message here.")
            .disabled(true)
    });

    div().w(px(320.)).child(
        Field::new()
            .label("Message")
            .disabled(true)
            .child(message),
    )
}
