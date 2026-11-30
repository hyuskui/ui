//! With Spinner
//!
//! A small `Spinner` in the `leading` slot marks a badge whose state is still changing.
//! @order 3

use gpui::{div, prelude::*, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::spinner::{Spinner, SpinnerSize};

pub fn badge_with_spinner(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            Badge::new("Deleting")
                .variant(BadgeVariant::Destructive)
                .leading(Spinner::new().size(SpinnerSize::Sm).color(theme.destructive_foreground)),
        )
        .child(
            Badge::new("Generating")
                .variant(BadgeVariant::Secondary)
                .leading(Spinner::new().size(SpinnerSize::Sm).color(theme.secondary_foreground)),
        )
}
