//! With Spinner
//!
//! A small `Spinner` before or after the label marks a badge whose state is still changing.
//! @order 3

use gpui::{div, prelude::*, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::spinner::{Spinner, SpinnerSize};

pub fn badge_with_spinner(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .flex()
        .flex_wrap()
        .gap_2()
        .child(
            Badge::new("Deleting")
                .variant(BadgeVariant::Destructive)
                .leading(Spinner::new().size(SpinnerSize::Sm).color(theme.destructive)),
        )
        .child(
            Badge::new("Generating")
                .variant(BadgeVariant::Secondary)
                .trailing(Spinner::new().size(SpinnerSize::Sm).color(theme.secondary_foreground)),
        )
}
