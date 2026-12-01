//! Basic
//!
//! A checkbox with a label beside it.
//! @order 2

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::checkbox::Checkbox;

#[derive(Default)]
pub struct CheckboxBasic {
    accepted: bool,
}

impl Render for CheckboxBasic {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(224.)).child(
            Checkbox::new("checkbox-basic", self.accepted)
                .label("Accept terms and conditions")
                .on_toggle(cx.listener(|this, checked: &bool, _, cx| {
                    this.accepted = *checked;
                    cx.notify();
                })),
        )
    }
}
