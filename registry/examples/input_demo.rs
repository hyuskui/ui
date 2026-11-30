use gpui::{div, prelude::*, px, App, Window};

use crate::ui::input::TextInput;

pub fn input_demo(window: &mut Window, cx: &mut App) -> impl IntoElement {
    // A TextInput owns its text, selection and focus, so it lives in an Entity. In your own view,
    // create it once with `cx.new(|cx| TextInput::new(cx).placeholder("Email"))` and keep the
    // handle: read it with `email.read(cx).text()`, or `cx.subscribe(&email, ...)` to get
    // `InputEvent::Change` / `InputEvent::Submit`. `use_keyed_state` does the same here.
    let email = window.use_keyed_state("email", cx, |_, cx| TextInput::new(cx).placeholder("Email"));
    let disabled = window.use_keyed_state("disabled", cx, |_, cx| {
        TextInput::new(cx).placeholder("Disabled").disabled(true)
    });

    div()
        .w(px(320.))
        .flex()
        .flex_col()
        .gap_3()
        .child(email)
        .child(disabled)
}
