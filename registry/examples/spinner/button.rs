//! Button
//!
//! A spinner in a button's `leading` or `trailing` slot shows that its action is running. Color
//! it to match the button's text.
//! @order 3

use gpui::{div, prelude::*, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::spinner::Spinner;

pub fn spinner_button(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_4()
        .child(
            Button::new("loading", "Loading...")
                .size(ButtonSize::Sm)
                .disabled(true)
                .leading(Spinner::new().color(theme.primary_foreground)),
        )
        .child(
            Button::new("please-wait", "Please wait")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .disabled(true)
                .leading(Spinner::new().color(theme.foreground)),
        )
        .child(
            Button::new("processing", "Processing")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm)
                .disabled(true)
                .trailing(Spinner::new().color(theme.secondary_foreground)),
        )
}
