//! Switch
//!
//! `horizontal(true)` puts the label and description beside the control, like a settings row.
//! @order 7

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::field::Field;
use crate::ui::switch::Switch;

#[derive(Default)]
pub struct FieldSwitch {
    mfa: bool,
}

impl Render for FieldSwitch {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(400.)).child(
            Field::new()
                .horizontal(true)
                .label("Multi-factor authentication")
                .description(
                    "Enable multi-factor authentication. If you do not have a two-factor \
                     device, you can use a one-time code sent to your email.",
                )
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
