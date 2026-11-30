//! No Close Button
//!
//! `show_close_button(false)` hides the "×". The sheet still closes on Escape or a click on the
//! dimmed page.
//! @order 2

use gpui::{div, prelude::*, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::sheet::Sheet;

#[derive(Default)]
pub struct SheetNoCloseButton {
    open: bool,
}

impl Render for SheetNoCloseButton {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        Sheet::new("sheet-no-close", self.open)
            .trigger(Button::new("sheet-no-close-trigger", "Open Sheet").variant(ButtonVariant::Outline))
            .title("No Close Button")
            .description("This sheet doesn't have a close button in the top-right corner.")
            .show_close_button(false)
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .child(
                div()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child("Press Escape or click outside the sheet to close it."),
            )
    }
}
