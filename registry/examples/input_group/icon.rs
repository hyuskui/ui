//! Icon
//!
//! Icons as addons, before or after the text. Addons use the muted color.
//! @order 5

use gpui::{div, prelude::*, px, App, Window};

use crate::icons::{icon, CHECK, CREDIT_CARD, INFO, MAIL, SEARCH, STAR};
use crate::theme::ActiveTheme;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;

pub fn input_group_icon(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let field = |key: &'static str, placeholder: &'static str, window: &mut Window, cx: &mut App| {
        window.use_keyed_state(key, cx, move |_, cx| TextInput::new(cx).placeholder(placeholder).bare())
    };
    let search = field("input-group-icon-search", "Search...", window, cx);
    let email = field("input-group-icon-email", "Enter your email", window, cx);
    let card = field("input-group-icon-card", "Card number", window, cx);
    let rated = field("input-group-icon-rated", "Card number", window, cx);
    let muted = cx.theme().muted_foreground;
    let glyph = move |data: &'static [u8]| icon(data).text_color(muted);

    div()
        .w(px(384.))
        .flex()
        .flex_col()
        .gap_6()
        .child(InputGroup::new(search).leading(glyph(SEARCH)))
        .child(InputGroup::new(email).leading(glyph(MAIL)))
        .child(InputGroup::new(card).leading(glyph(CREDIT_CARD)).trailing(glyph(CHECK)))
        .child(InputGroup::new(rated).trailing(glyph(STAR)).trailing(glyph(INFO)))
}
