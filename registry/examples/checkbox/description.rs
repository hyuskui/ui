//! Description
//!
//! `description` adds muted helper text under the label. The box lines up with the first line.
//! @order 2

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::checkbox::Checkbox;

pub struct CheckboxDescription {
    accepted: bool,
}

// Starts checked, so `Default` is written out instead of derived.
impl Default for CheckboxDescription {
    fn default() -> Self {
        Self { accepted: true }
    }
}

impl Render for CheckboxDescription {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(360.)).child(
            Checkbox::new("checkbox-description", self.accepted)
                .label("Accept terms and conditions")
                .description("By clicking this checkbox, you agree to the terms and conditions.")
                .on_toggle(cx.listener(|this, checked: &bool, _, cx| {
                    this.accepted = *checked;
                    cx.notify();
                })),
        )
    }
}
