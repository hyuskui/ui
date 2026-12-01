//! Fieldset
//!
//! Put the group in a `FieldSet` to give it a legend and description.
//! @order 3

use gpui::{div, prelude::*, px, Context, FontWeight, Window};

use crate::ui::field::FieldSet;
use crate::ui::radio_group::RadioGroup;

pub struct RadioGroupFieldset {
    plan: Option<usize>,
}

// Starts on "Monthly", so `Default` is written out instead of derived.
impl Default for RadioGroupFieldset {
    fn default() -> Self {
        Self { plan: Some(0) }
    }
}

impl Render for RadioGroupFieldset {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(320.)).child(
            FieldSet::new()
                .legend("Subscription Plan")
                .label_legend(true)
                .description("Yearly and lifetime plans offer significant savings.")
                .child(
                    RadioGroup::new("radio-group-fieldset", self.plan)
                        .label_weight(FontWeight::NORMAL)
                        .option("Monthly ($9.99/month)")
                        .option("Yearly ($99.99/year)")
                        .option("Lifetime ($299.99)")
                        .on_change(cx.listener(|this, ix: &usize, _, cx| {
                            this.plan = Some(*ix);
                            cx.notify();
                        })),
                ),
        )
    }
}
