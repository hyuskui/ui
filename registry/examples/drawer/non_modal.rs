//! Non Modal
//!
//! `modal(false)` drops the scrim so the page stays usable while the drawer is open, and
//! `close_on_outside_click(false)` keeps it open while you click around. Try the counter.
//! @order 3

use gpui::{div, prelude::*, Context, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::drawer::Drawer;

#[derive(Default)]
pub struct DrawerNonModal {
    open: bool,
    clicks: usize,
}

impl Render for DrawerNonModal {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .gap_2()
            .child(
                Drawer::new("drawer-non-modal", self.open)
                    .trigger(Button::new("drawer-non-modal-trigger", "Open Drawer").variant(ButtonVariant::Outline))
                    .title("Non-modal drawer")
                    .description("The page behind stays interactive. Press Escape or Close to dismiss.")
                    .modal(false)
                    .close_on_outside_click(false)
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.open = *open;
                        cx.notify();
                    }))
                    .footer(
                        Button::new("drawer-non-modal-close", "Close")
                            .variant(ButtonVariant::Outline)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open = false;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                Button::new("drawer-non-modal-count", format!("Clicked {} times", self.clicks))
                    .variant(ButtonVariant::Secondary)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clicks += 1;
                        cx.notify();
                    })),
            )
    }
}
