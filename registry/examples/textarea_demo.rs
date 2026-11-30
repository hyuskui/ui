use gpui::{div, prelude::*, px, App, Window};

use crate::ui::button::Button;
use crate::ui::textarea::Textarea;

pub fn textarea_demo(window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Like `TextInput`, a textarea is an Entity: in your own view, create it once with `cx.new`.
    let message = window.use_keyed_state("message", cx, |_, cx| {
        Textarea::new(cx).placeholder("Type your message here.")
    });
    let empty = message.read(cx).text().trim().is_empty();

    div()
        .w(px(360.))
        .flex()
        .flex_col()
        .gap_2()
        .child(message.clone())
        .child(
            Button::new("send", "Send message")
                .disabled(empty)
                .on_click(move |_, window, cx| {
                    message.update(cx, |message, cx| message.set_text("", window, cx));
                }),
        )
}
