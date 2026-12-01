use gpui::{div, prelude::*, px, App, Window};

use crate::ui::field::Field;
use crate::ui::input::TextInput;

pub fn input_demo(window: &mut Window, cx: &mut App) -> impl IntoElement {
    // A TextInput owns its text, selection and focus, so it lives in an Entity. In your own view,
    // create it once with `cx.new(|cx| TextInput::new(cx).placeholder("sk-..."))` and keep the
    // handle: read it with `key.read(cx).text()`, or `cx.subscribe(&key, ...)` to get
    // `InputEvent::Change` / `InputEvent::Submit`. `use_keyed_state` does the same here.
    let key = window.use_keyed_state("input-demo-api-key", cx, |_, cx| {
        TextInput::new(cx).placeholder("sk-...").password()
    });

    div().w(px(320.)).child(
        Field::new()
            .label("API Key")
            .description("Your API key is encrypted and stored securely.")
            .child(key),
    )
}
