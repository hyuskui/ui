use gpui::{div, prelude::*, px, App, Window};

use crate::ui::textarea::Textarea;

pub fn textarea_demo(window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Like `TextInput`, a textarea is an Entity: in your own view, create it once with `cx.new`.
    let message = window.use_keyed_state("message", cx, |_, cx| {
        Textarea::new(cx).placeholder("Type your message here.")
    });

    div().w(px(320.)).child(message)
}
