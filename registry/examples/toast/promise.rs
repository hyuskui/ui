//! Promise
//!
//! `toast_promise` shows a loading toast while a task runs, then replaces it with the toast the
//! task returns.
//! @order 3

use std::time::Duration;

use gpui::{div, prelude::*, px};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::toast::{toast_promise, Toast, ToastKind, Toaster};

pub fn toast_promise_example() -> impl IntoElement {
    div()
        .w(px(672.0))
        .flex()
        .justify_center()
        .child(
            Button::new("toast-promise-trigger", "Create Event")
                .variant(ButtonVariant::Outline)
                .on_click(|_, _, cx| {
                    // Stands in for real work, such as a network request.
                    let request = cx.background_executor().timer(Duration::from_secs(2));
                    toast_promise(
                        Toast::default().description("Creating event…"),
                        async move {
                            request.await;
                            Toast::default().kind(ToastKind::Success).description("Event created.")
                        },
                        cx,
                    );
                }),
        )
        .child(Toaster::new())
}
