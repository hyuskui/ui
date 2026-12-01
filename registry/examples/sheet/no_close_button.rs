//! No Close Button
//!
//! Use `show_close_button(false)` to hide the close button.
//! @order 2
//! @height 288

use gpui::{prelude::*, Context, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::sheet::Sheet;

#[derive(Default)]
pub struct SheetNoCloseButton {
    open: bool,
}

impl Render for SheetNoCloseButton {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Sheet::new("sheet-no-close", self.open)
            .trigger(Button::new("sheet-no-close-trigger", "Open Sheet").variant(ButtonVariant::Outline))
            .title("No Close Button")
            .description("This sheet doesn't have a close button in the top-right corner. Click outside to close.")
            .show_close_button(false)
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
    }
}
