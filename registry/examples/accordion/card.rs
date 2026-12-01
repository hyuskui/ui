//! Card
//!
//! Put the accordion inside a Card for a settings or FAQ panel.
//! @order 5
//! @height 435

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::accordion::Accordion;
use crate::ui::card::Card;

pub struct AccordionCard {
    open: Option<usize>,
}

impl Default for AccordionCard {
    fn default() -> Self {
        Self { open: Some(0) }
    }
}

impl Render for AccordionCard {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // shadcn's preview keeps the card at its top edge while items open and close.
        div().w(px(384.0)).min_h(px(355.0)).child(
            Card::new()
                .title("Subscription & Billing")
                .description("Common questions about your account, plans, payments and cancellations.")
                .child(
                    Accordion::new("accordion-card")
                .item("What subscription plans do you offer?", "We offer three subscription tiers: Starter ($9/month), Professional ($29/month), and Enterprise ($99/month). Each plan includes increasing storage limits, API access, priority support, and team collaboration features.")
                .item("How does billing work?", "Billing occurs automatically at the start of each billing cycle. We accept all major credit cards, PayPal, and ACH transfers for enterprise customers. You'll receive an invoice via email after each payment.")
                .item("How do I cancel my subscription?", "You can cancel your subscription anytime from your account settings. There are no cancellation fees or penalties. Your access will continue until the end of your current billing period.")
                .open(self.open)
                .on_toggle(cx.listener(|this, ix: &usize, _, cx| {
                    // One item open at a time; clicking the open one closes it.
                    this.open = if this.open == Some(*ix) { None } else { Some(*ix) };
                    cx.notify();
                })),
                ),
        )
    }
}
