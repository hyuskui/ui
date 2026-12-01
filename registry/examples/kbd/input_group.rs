//! Input Group
//!
//! A `Kbd` as an `InputGroup` addon hints at the shortcut that focuses a search field.
//! @order 3

use gpui::{div, prelude::*, px, svg, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;
use crate::ui::kbd::Kbd;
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
            .trailing(
                // Keys in an input group take a 5px radius, like shadcn's
                // `[&>kbd]:rounded-[calc(var(--radius)-5px)]`.
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(Kbd::new("⌘").radius(px(5.0)))
                    .child(Kbd::new("K").radius(px(5.0))),
            ),
    )
}
