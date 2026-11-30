use gpui::{div, prelude::*, px, App, Window};

use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;
use crate::ui::kbd::Kbd;

pub fn input_group_demo(window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Grouped inputs are `.bare()`: the InputGroup draws the border and focus ring.
    let search = window.use_keyed_state("search", cx, |_, cx| {
        TextInput::new(cx).placeholder("Search...").bare()
    });
    let website = window.use_keyed_state("website", cx, |_, cx| {
        TextInput::new(cx).placeholder("example").bare()
    });
    let price = window.use_keyed_state("price", cx, |_, cx| {
        TextInput::new(cx).placeholder("0.00").bare()
    });

    div()
        .w(px(320.))
        .flex()
        .flex_col()
        .gap_3()
        .child(InputGroup::new(search).trailing(Kbd::new("/")))
        .child(InputGroup::new(website).leading("https://").trailing(".com"))
        .child(InputGroup::new(price).leading("$").trailing("USD"))
}
