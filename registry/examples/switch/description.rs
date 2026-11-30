//! Description
//!
//! `description` adds helper text under the label and moves the switch to the end of the row.
//! @order 1

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::switch::Switch;

#[derive(Default)]
pub struct SwitchDescription {
    shared: bool,
}

impl Render for SwitchDescription {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(400.)).child(
            Switch::new("switch-description", self.shared)
                .label("Share across devices")
                .description("Focus is shared across devices, and turns off when you leave the app.")
                .on_toggle(cx.listener(|this, on: &bool, _, cx| {
                    this.shared = *on;
                    cx.notify();
                })),
        )
    }
}
