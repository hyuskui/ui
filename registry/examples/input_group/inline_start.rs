//! Inline Start
//!
//! `leading` puts an addon before the text.
//! @order 1

use gpui::{div, prelude::*, px, App, Window};

use crate::icons::{icon, SEARCH};
use crate::theme::ActiveTheme;
use crate::ui::field::Field;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;

pub fn input_group_inline_start(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let search = window.use_keyed_state("input-group-inline-start", cx, |_, cx| {
        TextInput::new(cx).placeholder("Search...").bare()
    });
    let muted = cx.theme().muted_foreground;

    div().w(px(384.)).child(
        Field::new()
            .label("Input")
            .description("Icon positioned at the start.")
            .child(InputGroup::new(search).leading(icon(SEARCH).text_color(muted))),
    )
}
