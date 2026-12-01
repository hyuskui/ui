//! Scrollable Content
//!
//! Long content can scroll while the header stays in view.
//! @order 4
//! @height 288

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dialog::Dialog;

const LOREM: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor \
    incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco \
    laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit \
    esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa \
    qui officia deserunt mollit anim id est laborum.";

#[derive(Default)]
pub struct DialogScrollableContent {
    open: bool,
}

impl Render for DialogScrollableContent {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Dialog::new("dialog-scrollable", self.open)
            .trigger(Button::new("dialog-scrollable-trigger", "Scrollable Content").variant(ButtonVariant::Outline))
            .title("Scrollable Content")
            .description("This is a dialog with scrollable content.")
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .child(
                // At most half the window tall; the paragraphs scroll inside it.
                div()
                    .id("dialog-scrollable-body")
                    .max_h(window.viewport_size().height * 0.5)
                    .overflow_y_scroll()
                    .children((0..10).map(|_| div().mb_4().text_sm().line_height(px(21.0)).child(LOREM))),
            )
    }
}
