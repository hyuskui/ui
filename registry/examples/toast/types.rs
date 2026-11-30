//! Types
//!
//! `kind` adds a status icon: `ToastKind::Success`, `Info`, `Warning` or `Error`.
//! @order 1

use gpui::{div, prelude::*, px};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::toast::{toast, Toast, ToastKind, Toaster};

const KINDS: [(&str, ToastKind, &str); 5] = [
    ("Default", ToastKind::Default, "Event has been created"),
    ("Success", ToastKind::Success, "Event has been created"),
    ("Info", ToastKind::Info, "Be at the area 10 minutes before the event time"),
    ("Warning", ToastKind::Warning, "Event start time cannot be earlier than 8am"),
    ("Error", ToastKind::Error, "Event has not been created"),
];

pub fn toast_types() -> impl IntoElement {
    // The buttons sit at the left so toasts stacking up in the bottom-right corner never cover them.
    div()
        .w(px(672.0))
        .flex()
        .flex_wrap()
        .gap_2()
        .children(KINDS.into_iter().enumerate().map(|(ix, (label, kind, title))| {
            Button::new(("toast-type", ix), label)
                .variant(ButtonVariant::Outline)
                .on_click(move |_, _, cx| toast(Toast::new(title).kind(kind), cx))
        }))
        // Render once near the root of your app; it draws over everything else.
        .child(Toaster::new())
}
