//! Invalid
//!
//! `invalid(true)` draws a destructive border, ring and label, like `aria-invalid`. Once
//! checked, the box fills with the primary color and keeps the ring.
//! @order 1

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::checkbox::Checkbox;

#[derive(Default)]
pub struct CheckboxInvalid {
    accepted: bool,
}

impl Render for CheckboxInvalid {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(224.)).child(
            Checkbox::new("checkbox-invalid", self.accepted)
                .label("Accept terms and conditions")
                .invalid(true)
                .on_toggle(cx.listener(|this, checked: &bool, _, cx| {
                    this.accepted = *checked;
                    cx.notify();
                })),
        )
    }
}
