//! Types
//!
//! `kind` adds a status icon: `ToastKind::Success`, `Info`, `Warning`, `Error` or `Loading`.
//! @order 1

use gpui::{div, prelude::*, px};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::toast::{toast, Toast, ToastKind, Toaster};

const KINDS: [(&str, ToastKind, &str); 5] = [
    ("Default", ToastKind::Default, "Event has been created."),
    ("Success", ToastKind::Success, "Event has been created."),
    ("Info", ToastKind::Info, "Arrive 10 minutes before the event."),
    ("Warning", ToastKind::Warning, "The event cannot start before 8:00 AM."),
    ("Error", ToastKind::Error, "The event could not be created."),
];

pub fn toast_types() -> impl IntoElement {
    div()
        .w(px(672.0))
        .flex()
        .justify_center()
        .flex_wrap()
        .gap_2()
        .children(KINDS.into_iter().enumerate().map(|(ix, (label, kind, description))| {
            Button::new(("toast-type", ix), label)
                .variant(ButtonVariant::Outline)
                .on_click(move |_, _, cx| toast(Toast::default().kind(kind).description(description), cx))
        }))
        // Render once near the root of your app; it draws over everything else.
        .child(Toaster::new())
}
