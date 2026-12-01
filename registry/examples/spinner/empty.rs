//! Empty
//!
//! A spinner as the `Empty` state's media while a request is being processed, with a way to
//! cancel it.
//! @order 6

use gpui::{div, prelude::*, px, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::empty::Empty;
use crate::ui::spinner::Spinner;

pub fn spinner_empty(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    // shadcn's icon media: a 32px `bg-muted` tile, rounded-lg, around a 16px icon.
    let media = div()
        .size(px(32.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme.radius_lg())
        .bg(theme.muted)
        .child(Spinner::new().color(theme.foreground));
    div().w_full().child(
        Empty::new("Processing your request")
            .description("Please wait while we process your request. Do not refresh the page.")
            .media(media)
            .child(
                Button::new("cancel", "Cancel")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm),
            ),
    )
}
