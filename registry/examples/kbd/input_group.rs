//! Input Group
//!
//! A `Kbd` as an `InputGroup` addon hints at the shortcut that focuses a search field.
//! @order 3

use gpui::{div, prelude::*, px, svg, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;
use crate::ui::kbd::{Kbd, KbdGroup};
use crate::icons::SEARCH;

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
