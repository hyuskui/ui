//! Spinner
//!
//! A `Spinner` addon shows work in progress, such as saving or checking availability.
//! @order 7

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;
use crate::ui::spinner::{Spinner, SpinnerSize};

pub fn input_group_spinner(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let search = window.use_keyed_state("input-group-spinner-search", cx, |_, cx| {
        TextInput::new(cx).placeholder("Searching...").bare()
    });
    let saving = window.use_keyed_state("input-group-spinner-saving", cx, |_, cx| {
        TextInput::new(cx).default_value("Untitled document").bare()
    });

    div()
        .w(px(360.))
        .flex()
        .flex_col()
        .gap_4()
        .child(InputGroup::new(search).trailing(Spinner::new().size(SpinnerSize::Sm)))
        .child(
            InputGroup::new(saving)
                .trailing(Spinner::new().size(SpinnerSize::Sm))
                .trailing("Saving..."),
        )
}
