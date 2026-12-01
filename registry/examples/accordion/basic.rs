//! Basic
//!
//! One item open at a time: opening another closes the first, and clicking the open one closes it.
//! @order 1
//! @height 300

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::accordion::Accordion;

pub struct AccordionBasic {
    open: Option<usize>,
}

impl Default for AccordionBasic {
    fn default() -> Self {
        Self { open: Some(0) }
    }
}

impl Render for AccordionBasic {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // shadcn's preview keeps the accordion at its top edge while items open and close.
        div().w(px(384.0)).min_h(px(220.0)).child(
            Accordion::new("accordion-basic")
                .item("How do I reset my password?", "Click on 'Forgot Password' on the login page, enter your email address, and we'll send you a link to reset your password. The link will expire in 24 hours.")
                .item("Can I change my subscription plan?", "Yes, you can upgrade or downgrade your plan at any time from your account settings. Changes will be reflected in your next billing cycle.")
                .item("What payment methods do you accept?", "We accept all major credit cards, PayPal, and bank transfers. All payments are processed securely through our payment partners.")
                .open(self.open)
                .on_toggle(cx.listener(|this, ix: &usize, _, cx| {
                    // One item open at a time; clicking the open one closes it.
                    this.open = if this.open == Some(*ix) { None } else { Some(*ix) };
                    cx.notify();
                })),
        )
    }
}
