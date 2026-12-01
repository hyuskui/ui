//! Kbd
//!
//! Show a keyboard shortcut hint at the end of a search field with `Kbd`.
//! @order 8

use gpui::{div, prelude::*, px, App, Window};

use crate::icons::{icon, SEARCH};
use crate::theme::ActiveTheme;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;
use crate::ui::kbd::Kbd;

pub fn input_group_kbd(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let search = window.use_keyed_state("input-group-kbd-search", cx, |_, cx| {
        TextInput::new(cx).placeholder("Search...").bare()
    });
    let muted = cx.theme().muted_foreground;

    div().w(px(384.)).child(
        InputGroup::new(search)
            .leading(icon(SEARCH).text_color(muted))
            // A `Kbd` addon sits 2.4px closer to the edge (`has-[>kbd]:mr-[-0.15rem]`).
            .trailing(div().mr(px(-2.4)).child(Kbd::new("⌘K"))),
    )
}
