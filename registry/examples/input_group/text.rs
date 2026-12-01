//! Text
//!
//! Text addons for currency symbols, units, URL parts and email domains. A `block_end` row
//! makes room for a live character count.
//! @order 6

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;
use crate::ui::textarea::Textarea;

const MAX_CHARS: usize = 120;

pub fn input_group_text(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let price = window.use_keyed_state("input-group-text-price", cx, |_, cx| {
        TextInput::new(cx).placeholder("0.00").bare()
    });
    let url = window.use_keyed_state("input-group-text-url", cx, |_, cx| {
        TextInput::new(cx).placeholder("example.com").bare()
    });
    let user = window.use_keyed_state("input-group-text-user", cx, |_, cx| {
        TextInput::new(cx).placeholder("Enter your username").bare()
    });
    let message = window.use_keyed_state("input-group-text-message", cx, |_, cx| {
        Textarea::new(cx).placeholder("Enter your message").bare()
    });
    let left = MAX_CHARS.saturating_sub(message.read(cx).text().chars().count());

    div()
        .w(px(384.))
        .flex()
        .flex_col()
        .gap_6()
        .child(InputGroup::new(price).leading("$").trailing("USD"))
        .child(InputGroup::new(url).leading("https://").trailing(".com"))
        .child(InputGroup::new(user).trailing("@company.com"))
        .child(InputGroup::new(message).block_end(div().text_xs().child(format!("{left} characters left"))))
}
