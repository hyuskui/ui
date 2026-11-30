//! Action
//!
//! `action` adds a button to the toast, such as "Undo". Clicking it runs the handler and
//! dismisses the toast.
//! @order 2

use gpui::{div, prelude::*, px, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::toast::{toast, Toast, Toaster};

#[derive(Default)]
pub struct ToastAction {
    undone: usize,
}

impl Render for ToastAction {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let view = cx.entity().downgrade();
        div()
            .w(px(672.0))
            .flex()
            .justify_center()
            .items_center()
            .gap_4()
            .child(
                Button::new("toast-action-trigger", "Archive email")
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_, _, cx| {
                        let view = view.clone();
                        toast(
                            Toast::new("Email archived").action("Undo", move |_, _, cx| {
                                // The toast can outlive the view, so hold it weakly.
                                view.update(cx, |this, cx| {
                                    this.undone += 1;
                                    cx.notify();
                                })
                                .ok();
                            }),
                            cx,
                        );
                    }),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(format!("Undone {} times", self.undone)),
            )
            .child(Toaster::new())
    }
}
