//! Invalid
//!
//! `invalid(true)` draws a destructive border, ring and label, like `aria-invalid`.
//! @order 4

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::switch::Switch;

#[derive(Default)]
pub struct SwitchInvalid {
    accepted: bool,
}

impl Render for SwitchInvalid {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(384.)).child(
            Switch::new("switch-invalid", self.accepted)
                .label("Accept terms and conditions")
                .description("You must accept the terms and conditions to continue.")
                .invalid(true)
                .on_toggle(cx.listener(|this, on: &bool, _, cx| {
                    this.accepted = *on;
                    cx.notify();
                })),
        )
    }
}
