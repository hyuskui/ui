//! Disabled
//!
//! Pass indices to `disabled` to dim items and ignore clicks on them.
//! @order 2

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::accordion::Accordion;

#[derive(Default)]
pub struct AccordionDisabled {
    open: Option<usize>,
}

impl Render for AccordionDisabled {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(420.0)).child(
            Accordion::new("accordion-disabled")
                .item("Can I change my username?", "Yes, once every 30 days from your profile settings.")
                .item("Can I delete my account?", "Contact support. This option is turned off for team accounts.")
                .item("Can I export my data?", "Yes. Exports arrive by email within an hour.")
                .open(self.open)
                .disabled([1])
                .on_toggle(cx.listener(|this, ix: &usize, _, cx| {
                    this.open = if this.open == Some(*ix) { None } else { Some(*ix) };
                    cx.notify();
                })),
        )
    }
}
