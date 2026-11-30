//! Radio
//!
//! A `RadioGroup` under a `FieldSet` legend.
//! @order 6

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::field::FieldSet;
use crate::ui::radio_group::RadioGroup;

#[derive(Default)]
pub struct FieldRadio {
    plan: Option<usize>,
}

impl Render for FieldRadio {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(360.)).child(
            FieldSet::new()
                .legend("Subscription Plan")
                .description("Yearly and lifetime plans offer significant savings.")
                .child(
                    RadioGroup::new("field-radio-plan", self.plan)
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
