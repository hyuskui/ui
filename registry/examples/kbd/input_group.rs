//! Input Group
//!
//! A `Kbd` as an `InputGroup` addon hints at the shortcut that focuses a search field.
//! @order 3

use gpui::{div, prelude::*, px, svg, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;
use crate::ui::kbd::{Kbd, KbdGroup};

const SEARCH: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>"#;

pub fn kbd_input_group(window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Grouped inputs are `.bare()`: the InputGroup draws the border and focus ring.
    let search = window.use_keyed_state("kbd-search", cx, |_, cx| {
        TextInput::new(cx).placeholder("Search...").bare()
    });
    let muted = cx.theme().muted_foreground;

    div().w(px(320.0)).child(
        InputGroup::new(search)
            .leading(svg().data(SEARCH).flex_none().size(px(16.0)).text_color(muted))
            .trailing(KbdGroup::new().child(Kbd::new("⌘")).child(Kbd::new("K"))),
    )
}
