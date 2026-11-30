//! Invalid
//!
//! `invalid(true)` draws a destructive ring and label, like `aria-invalid`. Pair it with an
//! error message; here both clear once the switch is on.
//! @order 4

use gpui::{div, prelude::*, px, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::switch::Switch;

#[derive(Default)]
pub struct SwitchInvalid {
    accepted: bool,
}

impl Render for SwitchInvalid {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let invalid = !self.accepted;
        let destructive = cx.theme().destructive;

        div()
            .w(px(400.))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                Switch::new("switch-invalid", self.accepted)
                    .label("Accept terms and conditions")
                    .invalid(invalid)
                    .on_toggle(cx.listener(|this, on: &bool, _, cx| {
                        this.accepted = *on;
                        cx.notify();
                    })),
            )
            .when(invalid, |this| {
                this.child(
                    div()
                        .text_sm()
                        .text_color(destructive)
                        .child("You must accept the terms and conditions to continue."),
                )
            })
    }
}
