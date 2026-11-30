use gpui::{div, prelude::*, px, App, Window};

use crate::ui::field::Field;
use crate::ui::input::TextInput;

pub fn field_demo(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let username = window.use_keyed_state("username", cx, |_, cx| {
        TextInput::new(cx).placeholder("hyuskui")
    });
    let email = window.use_keyed_state("email", cx, |_, cx| {
        TextInput::new(cx).default_value("hello@").placeholder("you@example.com")
    });

    let address = email.read(cx).text();
    let valid = address.is_empty()
        || address
            .split_once('@')
            .is_some_and(|(name, domain)| !name.is_empty() && domain.contains('.'));
    email.update(cx, |email, cx| email.set_invalid(!valid, cx));

    div()
        .w(px(360.))
        .flex()
        .flex_col()
        .gap_6()
        .child(
            Field::new()
                .label("Username")
                .description("Choose a unique username for your account.")
                .child(username),
        )
        .child(
            Field::new()
                .label("Email")
                .when(!valid, |field| field.error("Enter a valid email address."))
                .child(email),
        )
}
