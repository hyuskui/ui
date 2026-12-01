//! Choice Card
//!
//! `RadioGroup::cards` turns each option into a selectable card with a title and description.
//! @order 9

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::field::FieldSet;
use crate::ui::radio_group::RadioGroup;

pub struct FieldChoiceCard {
    environment: Option<usize>,
}

// Starts with the first card selected, so `Default` is written out instead of derived.
impl Default for FieldChoiceCard {
    fn default() -> Self {
        Self { environment: Some(0) }
    }
}

impl Render for FieldChoiceCard {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(320.)).child(
            FieldSet::new()
                .legend("Compute Environment")
                .label_legend(true)
                .description("Select the compute environment for your cluster.")
                .child(
                    RadioGroup::new("field-choice-card", self.environment)
                        .cards(true)
                        .option_with_description(
                            "Kubernetes",
                            "Run GPU workloads on a K8s cluster.",
                        )
                        .option_with_description(
                            "Virtual Machine",
                            "Access a cluster to run GPU workloads.",
                        )
                        .on_change(cx.listener(|this, ix: &usize, _, cx| {
                            this.environment = Some(*ix);
                            cx.notify();
                        })),
                ),
        )
    }
}
