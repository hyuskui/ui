//! Disabled
//!
//! `disabled_option` turns off one option: it is skipped by the arrow keys and ignores
//! clicks. `disabled(true)` on the group turns off every option.
//! @order 4

use gpui::{prelude::*, Context, FontWeight, Window};

use crate::ui::radio_group::RadioGroup;

pub struct RadioGroupDisabled {
    selected: Option<usize>,
}

// Starts on "Option 2", so `Default` is written out instead of derived.
impl Default for RadioGroupDisabled {
    fn default() -> Self {
        Self { selected: Some(1) }
    }
}

impl Render for RadioGroupDisabled {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        RadioGroup::new("radio-group-disabled", self.selected)
            .label_weight(FontWeight::NORMAL)
            .disabled_option("Disabled")
            .option("Option 2")
            .option("Option 3")
            .on_change(cx.listener(|this, ix: &usize, _, cx| {
                this.selected = Some(*ix);
                cx.notify();
            }))
    }
}
