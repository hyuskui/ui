//! Sticky Footer
//!
//! Keep actions visible while the content scrolls: the `footer` sits outside the scroll container.
//! @order 3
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
pub struct DialogStickyFooter {
    open: bool,
}

impl Render for DialogStickyFooter {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Dialog::new("dialog-sticky-footer", self.open)
            .trigger(Button::new("dialog-sticky-footer-trigger", "Sticky Footer").variant(ButtonVariant::Outline))
            .title("Sticky Footer")
            .description("This dialog has a sticky footer that stays visible while the content scrolls.")
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .child(
                // At most half the window tall; the paragraphs scroll inside it.
                div()
                    .id("dialog-sticky-footer-body")
                    .max_h(window.viewport_size().height * 0.5)
                    .overflow_y_scroll()
                    .children((0..10).map(|_| div().mb_4().text_sm().line_height(px(21.0)).child(LOREM))),
            )
            .footer(
                Button::new("dialog-sticky-footer-close", "Close")
                    .variant(ButtonVariant::Outline)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open = false;
                        cx.notify();
                    })),
            )
    }
}
