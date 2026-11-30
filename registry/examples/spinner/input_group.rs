//! Input Group
//!
//! A spinner as an `InputGroup` addon shows that the value is being checked or sent.
//! @order 5

use gpui::{div, prelude::*, px, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;
use crate::ui::spinner::Spinner;

pub fn spinner_input_group(window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Grouped inputs are `.bare()`: the InputGroup draws the border and focus ring.
    let message = window.use_keyed_state("spinner-message", cx, |_, cx| {
        TextInput::new(cx).placeholder("Send a message...").bare()
    });
    let muted = cx.theme().muted_foreground;

    div().w(px(320.0)).child(
        InputGroup::new(message).trailing(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child("Validating")
                .child(Spinner::new().color(muted)),
        ),
    )
}
