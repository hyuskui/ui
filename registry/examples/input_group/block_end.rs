//! Block End
//!
//! `block_end` adds a footer row below the input or textarea, such as a unit or a counter and
//! an action.
//! @order 4

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::button::Button;
use crate::ui::field::Field;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;
use crate::ui::textarea::Textarea;

pub fn input_group_block_end(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let amount = window.use_keyed_state("input-group-block-end-input", cx, |_, cx| {
        TextInput::new(cx).placeholder("Enter amount").bare()
    });
    let comment = window.use_keyed_state("input-group-block-end-textarea", cx, |_, cx| {
        Textarea::new(cx).placeholder("Write a comment...").bare()
    });
    let length = comment.read(cx).text().chars().count();

    div()
        .w(px(384.))
        .flex()
        .flex_col()
        .gap_5()
        .child(
            Field::new()
                .label("Input")
                .description("Footer positioned below the input.")
                .child(InputGroup::new(amount).block_end("USD")),
        )
        .child(
            Field::new()
                .label("Textarea")
                .description("Footer positioned below the textarea.")
                .child(
                    InputGroup::new(comment).block_end(
                        div()
                            .flex()
                            .flex_1()
                            .items_center()
                            .child(format!("{length}/280"))
                            .child(div().flex_1())
                            .child(Button::new("input-group-block-end-post", "Post")),
                    ),
                ),
        )
}
