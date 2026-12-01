//! Custom Input
//!
//! Any multi-line input works in a group. This one grows with its text, with a submit button in
//! the footer.
//! @order 12

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::button::Button;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;

pub fn input_group_custom(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let text = window.use_keyed_state("input-group-custom", cx, |_, cx| {
        TextInput::new(cx).multi_line(1).placeholder("Autoresize textarea...").bare()
    });

    div().w(px(384.)).child(
        InputGroup::new(text).block_end(
            div()
                .flex()
                .flex_1()
                .child(div().flex_1())
                .child(Button::new("input-group-custom-submit", "Submit")),
        ),
    )
}
