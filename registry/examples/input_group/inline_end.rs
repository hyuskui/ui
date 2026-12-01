//! Inline End
//!
//! `trailing` puts an addon after the text.
//! @order 2

use gpui::{div, prelude::*, px, App, Window};

use crate::icons::{icon, EYE_OFF};
use crate::theme::ActiveTheme;
use crate::ui::field::Field;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;

pub fn input_group_inline_end(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let password = window.use_keyed_state("input-group-inline-end", cx, |_, cx| {
        TextInput::new(cx).placeholder("Enter password").password().bare()
    });
    let muted = cx.theme().muted_foreground;

    div().w(px(384.)).child(
        Field::new()
            .label("Input")
            .description("Icon positioned at the end.")
            .child(InputGroup::new(password).trailing(icon(EYE_OFF).text_color(muted))),
    )
}
