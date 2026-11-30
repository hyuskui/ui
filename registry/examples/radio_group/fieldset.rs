//! Fieldset
//!
//! Put the group in a `FieldSet` to give it a legend and description.
//! @order 3

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::field::FieldSet;
use crate::ui::radio_group::RadioGroup;

#[derive(Default)]
pub struct RadioGroupFieldset {
    plan: Option<usize>,
}

impl Render for RadioGroupFieldset {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(360.)).child(
            FieldSet::new()
                .legend("Subscription Plan")
                .description("Yearly and lifetime plans offer significant savings.")
                .child(
                    RadioGroup::new("radio-group-fieldset", self.plan)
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
