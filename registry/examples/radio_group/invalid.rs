//! Invalid
//!
//! `invalid(true)` draws destructive circles, rings and labels, like `aria-invalid`. The
//! checked option fills with the primary color and keeps its ring.
//! @order 5

use gpui::{div, prelude::*, px, Context, FontWeight, Window};

use crate::ui::field::FieldSet;
use crate::ui::radio_group::RadioGroup;

pub struct RadioGroupInvalid {
    channel: Option<usize>,
}

// Starts on "Email only", so `Default` is written out instead of derived.
impl Default for RadioGroupInvalid {
    fn default() -> Self {
        Self { channel: Some(0) }
    }
}

impl Render for RadioGroupInvalid {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(320.)).child(
            FieldSet::new()
                .legend("Notification Preferences")
                .label_legend(true)
                .description("Choose how you want to receive notifications.")
                .child(
                    RadioGroup::new("radio-group-invalid", self.channel)
                        .label_weight(FontWeight::NORMAL)
                        .option("Email only")
                        .option("SMS only")
                        .option("Both Email & SMS")
                        .invalid(true)
                        .on_change(cx.listener(|this, ix: &usize, _, cx| {
                            this.channel = Some(*ix);
                            cx.notify();
                        })),
                ),
        )
    }
}
