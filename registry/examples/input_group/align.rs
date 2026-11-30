//! Align
//!
//! `leading` and `trailing` place addons at the start and end of the line; `block_start` and
//! `block_end` add full-width rows above and below the input.
//! @order 1

use gpui::{div, prelude::*, px, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;

pub fn input_group_align(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let start = window.use_keyed_state("input-group-align-start", cx, |_, cx| {
        TextInput::new(cx).placeholder("Inline start").bare()
    });
    let end = window.use_keyed_state("input-group-align-end", cx, |_, cx| {
        TextInput::new(cx).placeholder("Inline end").bare()
    });
    let top = window.use_keyed_state("input-group-align-block-start", cx, |_, cx| {
        TextInput::new(cx).placeholder("Jordan Lee").bare()
    });
    let bottom = window.use_keyed_state("input-group-align-block-end", cx, |_, cx| {
        TextInput::new(cx).placeholder("Write a short bio").bare()
    });
    let bio_length = bottom.read(cx).text().chars().count();
    let foreground = cx.theme().foreground;

    div()
        .w(px(360.))
        .flex()
        .flex_col()
        .gap_4()
        .child(InputGroup::new(start).leading("@"))
        .child(InputGroup::new(end).trailing("USD"))
        .child(
            InputGroup::new(top).block_start(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(foreground)
                    .child("Full Name"),
            ),
        )
        .child(InputGroup::new(bottom).block_end(format!("{bio_length}/280 characters")))
}
