//! Spinner
//!
//! Put a `Spinner` in the `leading` or `trailing` slot and disable the button while the work runs.
//! Color the spinner to match the variant's text.
//! @order 11

use gpui::{div, prelude::*, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::spinner::Spinner;

pub fn button_spinner(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            Button::new("generating", "Generating")
                .variant(ButtonVariant::Outline)
                .disabled(true)
                .leading(Spinner::new().color(theme.foreground)),
        )
        .child(
            Button::new("downloading", "Downloading")
                .variant(ButtonVariant::Secondary)
                .disabled(true)
                .trailing(Spinner::new().color(theme.secondary_foreground)),
        )
}
