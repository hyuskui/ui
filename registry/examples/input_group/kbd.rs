//! Kbd
//!
//! Show a keyboard shortcut hint at the end of a search field with `Kbd`.
//! @order 5

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;
use crate::ui::kbd::Kbd;

pub fn input_group_kbd(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let search = window.use_keyed_state("input-group-kbd-search", cx, |_, cx| {
        TextInput::new(cx).placeholder("Search...").bare()
    });

    div()
        .w(px(360.))
        .child(InputGroup::new(search).trailing(Kbd::new("⌘K")))
}
