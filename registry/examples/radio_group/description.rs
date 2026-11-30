//! Description
//!
//! `option_with_description` adds muted helper text under an option's label.
//! @order 1

use gpui::{prelude::*, Context, Window};

use crate::ui::radio_group::RadioGroup;

pub struct RadioGroupDescription {
    spacing: Option<usize>,
}

// Starts on "Comfortable", so `Default` is written out instead of derived.
impl Default for RadioGroupDescription {
    fn default() -> Self {
        Self { spacing: Some(1) }
    }
}

impl Render for RadioGroupDescription {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        RadioGroup::new("radio-group-description", self.spacing)
            .option_with_description("Default", "Standard spacing for most use cases.")
            .option_with_description("Comfortable", "More space between elements.")
            .option_with_description("Compact", "Minimal spacing for dense layouts.")
            .on_change(cx.listener(|this, ix: &usize, _, cx| {
                this.spacing = Some(*ix);
                cx.notify();
            }))
    }
}
