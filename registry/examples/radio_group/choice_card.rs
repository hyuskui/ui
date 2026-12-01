//! Choice Card
//!
//! `cards(true)` draws each option as a full-width card; the whole card is clickable and the
//! selected one is highlighted.
//! @order 2

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::radio_group::RadioGroup;

pub struct RadioGroupChoiceCard {
    plan: Option<usize>,
}

// Starts on "Plus", so `Default` is written out instead of derived.
impl Default for RadioGroupChoiceCard {
    fn default() -> Self {
        Self { plan: Some(0) }
    }
}

impl Render for RadioGroupChoiceCard {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(384.)).child(
            RadioGroup::new("radio-group-choice-card", self.plan)
                .cards(true)
                .option_with_description("Plus", "For individuals and small teams.")
                .option_with_description("Pro", "For growing businesses.")
                .option_with_description("Enterprise", "For large teams and enterprises.")
                .on_change(cx.listener(|this, ix: &usize, _, cx| {
                    this.plan = Some(*ix);
                    cx.notify();
                })),
        )
    }
}
