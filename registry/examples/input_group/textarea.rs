//! Textarea
//!
//! A bare `Textarea` in a group with a header and a footer, like a small code editor.
//! `divided()` draws the lines between them and the text.
//! @order 11

use gpui::{div, prelude::*, px, App, FontWeight, Window};

use crate::icons::{icon, COPY, CORNER_DOWN_LEFT, FILE_CODE, REFRESH_CCW};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::input_group::InputGroup;
use crate::ui::textarea::Textarea;

const MONO: &str = "Geist Mono";

pub fn input_group_textarea(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let code = window.use_keyed_state("input-group-textarea-code", cx, |_, cx| {
        Textarea::new(cx).placeholder("console.log('Hello, world!');").bare()
    });
    let text = code.read(cx).text();
    let line = text.lines().count().max(1) + usize::from(text.ends_with('\n'));
    let column = text.rsplit('\n').next().map_or(0, |last| last.chars().count()) + 1;
    let theme = cx.theme();
    let (muted, primary_fg) = (theme.muted_foreground, theme.primary_foreground);
    let tool = |id: &'static str, data: &'static [u8]| {
        Button::new(id, "")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Xs)
            .icon_only()
            .leading(icon(data).size(px(14.)).text_color(muted))
    };

    div().w(px(448.)).child(
        InputGroup::new(code)
            .divided()
            .min_height(px(200.))
            .block_start(
                div()
                    .flex()
                    .flex_1()
                    .items_center()
                    .gap_2()
                    .child(icon(FILE_CODE).text_color(muted))
                    .child(div().font_family(MONO).font_weight(FontWeight::MEDIUM).child("script.js"))
                    .child(div().flex_1())
                    .child(tool("input-group-textarea-refresh", REFRESH_CCW))
                    .child(tool("input-group-textarea-copy", COPY)),
            )
            .block_end(
                div()
                    .flex()
                    .flex_1()
                    .items_center()
                    .child(format!("Line {line}, Column {column}"))
                    .child(div().flex_1())
                    .child(
                        Button::new("input-group-textarea-run", "Run")
                            .size(ButtonSize::Sm)
                            .trailing(icon(CORNER_DOWN_LEFT).size(px(14.)).text_color(primary_fg)),
                    ),
            ),
    )
}
