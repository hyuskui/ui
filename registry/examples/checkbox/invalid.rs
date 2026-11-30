//! Invalid
//!
//! `invalid(true)` draws a destructive border, ring and label, like `aria-invalid`. Here it
//! clears once the box is checked.
//! @order 1

use gpui::{prelude::*, Context, Window};

use crate::ui::checkbox::Checkbox;

#[derive(Default)]
pub struct CheckboxInvalid {
    accepted: bool,
}

impl Render for CheckboxInvalid {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Checkbox::new("checkbox-invalid", self.accepted)
            .label("Accept terms and conditions")
            .invalid(!self.accepted)
            .on_toggle(cx.listener(|this, checked: &bool, _, cx| {
                this.accepted = *checked;
                cx.notify();
            }))
    }
}
