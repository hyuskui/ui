//! Button
//!
//! Pair a textarea with a full-width submit button. The button is disabled while the message is
//! blank, and sending clears the text with `set_text`.
//! @order 4

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::button::Button;
use crate::ui::textarea::Textarea;

pub fn textarea_button(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let message = window.use_keyed_state("textarea-button-message", cx, |_, cx| {
        Textarea::new(cx).placeholder("Type your message here.")
    });

    div()
        .w(px(320.))
        .flex()
        .flex_col()
        .gap_2()
        .child(message.clone())
        .child(
            Button::new("textarea-button-send", "Send message")
                .on_click(move |_, window, cx| {
                    message.update(cx, |message, cx| message.set_text("", window, cx));
                }),
        )
}
