//! Badge
//!
//! A small spinner at the start or end of a badge marks a status that is still in progress.
//! @order 4

use gpui::{div, prelude::*, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::spinner::{Spinner, SpinnerSize};

pub fn spinner_badge(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let spinner = |color| Spinner::new().size(SpinnerSize::Sm).color(color);
    div()
        .flex()
        .items_center()
        .gap_4()
        .child(Badge::new("Syncing").leading(spinner(theme.primary_foreground)))
        .child(
            Badge::new("Updating")
                .variant(BadgeVariant::Secondary)
                .leading(spinner(theme.secondary_foreground)),
        )
        .child(
            Badge::new("Processing")
                .variant(BadgeVariant::Outline)
                .trailing(spinner(theme.foreground)),
        )
}
