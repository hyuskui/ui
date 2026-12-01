//! Input Group
//!
//! A spinner as an `InputGroup` addon shows that the value is being checked or sent.
//! @order 5

use gpui::{div, prelude::*, px, App, Window};

use crate::icons::{icon, ARROW_UP};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize};
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;
use crate::ui::spinner::Spinner;
use crate::ui::textarea::Textarea;

pub fn spinner_input_group(window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Grouped inputs are `.bare()`: the InputGroup draws the border and focus ring.
    let message = window.use_keyed_state("spinner-input-group-message", cx, |_, cx| {
        TextInput::new(cx).placeholder("Send a message...").disabled(true).bare()
    });
    let long_message = window.use_keyed_state("spinner-input-group-long-message", cx, |_, cx| {
        Textarea::new(cx).placeholder("Send a message...").disabled(true).bare()
    });
    let theme = cx.theme();
    let (muted, primary_fg) = (theme.muted_foreground, theme.primary_foreground);

    div()
        .w(px(448.0))
        .flex()
        .flex_col()
        .gap_4()
        .child(InputGroup::new(message).trailing(Spinner::new().color(muted)))
        .child(
            InputGroup::new(long_message).block_end(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(Spinner::new().color(muted))
                    .child("Validating...")
                    .child(
                        div().ml_auto().child(
                            Button::new("spinner-input-group-send", "")
                                .size(ButtonSize::Xs)
                                .icon_only()
                                .leading(icon(ARROW_UP).text_color(primary_fg)),
                        ),
                    ),
            ),
        )
}
