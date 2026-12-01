//! Disabled
//!
//! Pass indices to `disabled` to dim items and ignore clicks on them.
//! @order 3
//! @height 300

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::accordion::Accordion;

pub struct AccordionDisabled {
    open: Option<usize>,
}

impl Default for AccordionDisabled {
    fn default() -> Self {
        Self { open: None }
    }
}

impl Render for AccordionDisabled {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // shadcn's preview keeps the accordion at its top edge while items open and close.
        div().w(px(384.0)).min_h(px(220.0)).child(
            Accordion::new("accordion-disabled")
                .item("Can I access my account history?", "Yes, you can view your complete account history including all transactions, plan changes, and support tickets in the Account History section of your dashboard.")
                .item("Premium feature information", "This section contains information about premium features. Upgrade your plan to access this content.")
                .item("How do I update my email address?", "You can update your email address in your account settings. You'll receive a verification email at your new address to confirm the change.")
                .open(self.open)
                .disabled([1])
                .on_toggle(cx.listener(|this, ix: &usize, _, cx| {
                    // One item open at a time; clicking the open one closes it.
                    this.open = if this.open == Some(*ix) { None } else { Some(*ix) };
                    cx.notify();
                })),
        )
    }
}
