//! No Close Button
//!
//! `show_close_button(false)` hides the "×". The dialog still closes on Escape or a click outside.
//! @order 2

use gpui::{prelude::*, Context, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dialog::Dialog;

#[derive(Default)]
pub struct DialogNoCloseButton {
    open: bool,
}

impl Render for DialogNoCloseButton {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Dialog::new("dialog-no-close", self.open)
            .trigger(Button::new("dialog-no-close-trigger", "No Close Button").variant(ButtonVariant::Outline))
            .title("No Close Button")
            .description(
                "This dialog doesn't have a close button in the top-right corner. Press Escape or \
                 click outside to close it.",
            )
            .show_close_button(false)
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
    }
}
