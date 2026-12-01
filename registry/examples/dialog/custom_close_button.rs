//! Custom Close Button
//!
//! Replace the default close control with your own button in the `footer`.
//! @order 1
//! @height 288

use gpui::{prelude::*, px, Context, Focusable, Window};

use crate::ui::button::Button;
use crate::ui::dialog::Dialog;
use crate::ui::input::TextInput;

#[derive(Default)]
pub struct DialogCloseButton {
    open: bool,
}

impl Render for DialogCloseButton {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let link = window.use_keyed_state("dialog-close-button-link", cx, |_, cx| {
            TextInput::new(cx).default_value("https://ui.shadcn.com/docs/installation")
        });

        Dialog::new("dialog-close-button", self.open)
            .trigger(
                Button::new("dialog-close-button-trigger", "Share").variant(crate::ui::button::ButtonVariant::Outline),
            )
            .width(px(448.0))
            .initial_focus(link.read(cx).focus_handle(cx))
            .title("Share link")
            .description("Anyone who has this link will be able to view this.")
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .child(link)
            .footer_at_start(true)
            .footer(Button::new("dialog-close-button-close", "Close").on_click(cx.listener(
                |this, _, _, cx| {
                    this.open = false;
                    cx.notify();
                },
            )))
    }
}
