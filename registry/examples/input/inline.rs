//! Inline
//!
//! Put an input and a button in a row, with the input taking the remaining width.
//! @order 5

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::button::Button;
use crate::ui::input::TextInput;

pub fn input_inline(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let search = window.use_keyed_state("input-inline-search", cx, |_, cx| {
        TextInput::new(cx).placeholder("Search...")
    });

    div()
        .w(px(360.))
        .flex()
        .items_center()
        .gap_2()
        .child(div().flex_1().child(search))
        .child(Button::new("input-inline-submit", "Search"))
}
