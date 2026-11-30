//! Button
//!
//! A small ghost or secondary `Button` fits inside the group as an addon, for actions such as
//! copying the value or running a search.
//! @order 4

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;

pub fn input_group_button(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let url = window.use_keyed_state("input-group-button-url", cx, |_, cx| {
        TextInput::new(cx).default_value("hyuskui.com/docs").bare()
    });
    let search = window.use_keyed_state("input-group-button-search", cx, |_, cx| {
        TextInput::new(cx).placeholder("Type to search...").bare()
    });
    let copied = window.use_keyed_state("input-group-button-copied", cx, |_, _| false);
    let label = if *copied.read(cx) { "Copied" } else { "Copy" };
    let value = url.read(cx).text();

    div()
        .w(px(360.))
        .flex()
        .flex_col()
        .gap_4()
        .child(
            InputGroup::new(url).leading("https://").trailing(
                Button::new("input-group-button-copy", label)
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(move |_, _, cx| {
                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(format!(
                            "https://{value}"
                        )));
                        copied.update(cx, |copied, cx| {
                            *copied = true;
                            cx.notify();
                        });
                    }),
            ),
        )
        .child(
            InputGroup::new(search).trailing(
                Button::new("input-group-button-search-go", "Search")
                    .variant(ButtonVariant::Secondary)
                    .size(ButtonSize::Sm),
            ),
        )
}
