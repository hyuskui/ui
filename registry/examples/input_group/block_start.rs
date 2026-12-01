//! Block Start
//!
//! `block_start` adds a header row above the input or textarea.
//! @order 3

use gpui::{div, prelude::*, px, App, Window};

use crate::icons::{icon, COPY, FILE_CODE};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::field::Field;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;
use crate::ui::textarea::Textarea;

const MONO: &str = "Geist Mono";

pub fn input_group_block_start(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let name = window.use_keyed_state("input-group-block-start-input", cx, |_, cx| {
        TextInput::new(cx).placeholder("Enter your name").bare()
    });
    let script = window.use_keyed_state("input-group-block-start-textarea", cx, |_, cx| {
        Textarea::new(cx).placeholder("console.log('Hello, world!');").bare()
    });
    let muted = cx.theme().muted_foreground;

    div()
        .w(px(384.))
        .flex()
        .flex_col()
        .gap_5()
        .child(
            Field::new()
                .label("Input")
                .description("Header positioned above the input.")
                .child(InputGroup::new(name).block_start("Full Name")),
        )
        .child(
            Field::new()
                .label("Textarea")
                .description("Header positioned above the textarea.")
                .child(
                    // shadcn sets the textarea in mono (`font-mono`).
                    div().font_family(MONO).child(InputGroup::new(script).block_start(
                        div()
                            .flex()
                            .flex_1()
                            .items_center()
                            .gap_2()
                            .child(icon(FILE_CODE).text_color(muted))
                            .child(div().font_family(MONO).child("script.js"))
                            .child(div().flex_1())
                            .child(
                                Button::new("input-group-block-start-copy", "")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Xs)
                                    .icon_only()
                                    .leading(icon(COPY).size(px(14.)).text_color(muted)),
                            ),
                    )),
                ),
        )
}
