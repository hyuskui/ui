//! Spinner
//!
//! A `Spinner` addon shows work in progress, such as searching or saving.
//! @order 10

use gpui::{div, prelude::*, px, App, Window};

use crate::icons::LOADER;
use crate::theme::ActiveTheme;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;
use crate::ui::spinner::Spinner;

pub fn input_group_spinner(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let field = |key: &'static str, placeholder: &'static str, window: &mut Window, cx: &mut App| {
        window.use_keyed_state(key, cx, move |_, cx| TextInput::new(cx).placeholder(placeholder).bare())
    };
    let searching = field("input-group-spinner-searching", "Searching...", window, cx);
    let processing = field("input-group-spinner-processing", "Processing...", window, cx);
    let saving = field("input-group-spinner-saving", "Saving changes...", window, cx);
    let refreshing = field("input-group-spinner-refreshing", "Refreshing data...", window, cx);
    let muted = cx.theme().muted_foreground;
    let spinner = move || Spinner::new().color(muted);

    div()
        .w(px(384.))
        .flex()
        .flex_col()
        .gap_4()
        .child(InputGroup::new(searching).trailing(spinner()))
        .child(InputGroup::new(processing).leading(spinner()))
        .child(InputGroup::new(saving).trailing("Saving...").trailing(spinner()))
        .child(
            InputGroup::new(refreshing)
                .leading(Spinner::new().icon(LOADER).color(muted))
                .trailing("Please wait..."),
        )
}
