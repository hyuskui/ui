use gpui::{div, prelude::*, px, App, Window};

use crate::icons::{icon, SEARCH};
use crate::theme::ActiveTheme;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;

pub fn input_group_demo(window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Grouped inputs are `.bare()`: the InputGroup draws the border and focus ring.
    let search = window.use_keyed_state("search", cx, |_, cx| TextInput::new(cx).placeholder("Search...").bare());
    let muted = cx.theme().muted_foreground;

    div().w(px(320.)).child(
        InputGroup::new(search)
            .leading(icon(SEARCH).text_color(muted))
            .trailing("12 results"),
    )
}
