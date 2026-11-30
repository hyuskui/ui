//! Textarea
//!
//! A bare `Textarea` in a group with a header and a footer, like a small code editor. The group
//! grows with the text.
//! @order 8

use gpui::{div, prelude::*, px, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize};
use crate::ui::input_group::InputGroup;
use crate::ui::textarea::Textarea;

pub fn input_group_textarea(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let code = window.use_keyed_state("input-group-textarea-code", cx, |_, cx| {
        Textarea::new(cx)
            .placeholder("console.log('Hello, world!');")
            .bare()
    });
    let text = code.read(cx).text();
    let line = text.lines().count().max(1) + usize::from(text.ends_with('\n'));
    let column = text.rsplit('\n').next().map_or(0, |last| last.chars().count()) + 1;
    let foreground = cx.theme().foreground;

    div().w(px(420.)).child(
        InputGroup::new(code)
            .block_start(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(foreground)
                    .child("script.js"),
            )
            .block_end(format!("Line {line}, Column {column}"))
            .block_end(Button::new("input-group-textarea-run", "Run").size(ButtonSize::Sm)),
    )
}
