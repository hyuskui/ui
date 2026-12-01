//! Switch
//!
//! `horizontal(true)` puts the label and description beside the control, like a settings row.
//! @order 8

use gpui::{div, prelude::*, Context, Window};

use crate::ui::field::Field;
use crate::ui::switch::Switch;

#[derive(Default)]
pub struct FieldSwitch {
    mfa: bool,
}

impl Render for FieldSwitch {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().child(
            Field::new()
                .horizontal(true)
                .label("Multi-factor authentication")
                .child(
                    Switch::new("field-switch-mfa", self.mfa).on_toggle(cx.listener(
                        |this, on: &bool, _, cx| {
                            this.mfa = *on;
                            cx.notify();
                        },
                    )),
                ),
        )
    }
}
