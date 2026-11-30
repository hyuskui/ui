//! Invalid
//!
//! `invalid(true)` draws destructive circles and labels, like `aria-invalid`. Here the error
//! shows until an option is picked.
//! @order 5

use gpui::{div, prelude::*, px, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::field::FieldSet;
use crate::ui::radio_group::RadioGroup;

#[derive(Default)]
pub struct RadioGroupInvalid {
    channel: Option<usize>,
}

impl Render for RadioGroupInvalid {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let invalid = self.channel.is_none();
        let destructive = cx.theme().destructive;

        div().w(px(360.)).child(
            FieldSet::new()
                .legend("Notification Preferences")
                .description("Choose how you want to receive notifications.")
                .child(
                    RadioGroup::new("radio-group-invalid", self.channel)
                        .option("Email only")
                        .option("SMS only")
                        .option("Both Email & SMS")
                        .invalid(invalid)
                        .on_change(cx.listener(|this, ix: &usize, _, cx| {
                            this.channel = Some(*ix);
                            cx.notify();
                        })),
                )
                .when(invalid, |this| {
                    this.child(
                        div()
                            .text_sm()
                            .text_color(destructive)
                            .child("Please select a notification preference."),
                    )
                }),
        )
    }
}
