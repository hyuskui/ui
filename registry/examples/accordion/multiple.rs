//! Multiple
//!
//! Keep a list of open items instead of one, so several can stay open at once.
//! @order 2
//! @height 450

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::accordion::Accordion;

pub struct AccordionMultiple {
    open: Vec<usize>,
}

impl Default for AccordionMultiple {
    fn default() -> Self {
        Self { open: vec![0] }
    }
}

impl Render for AccordionMultiple {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // shadcn's preview keeps the accordion at its top edge while items open and close.
        div().w(px(384.0)).min_h(px(370.0)).child(
            Accordion::new("accordion-multiple")
                .item("Notification Settings", "Manage how you receive notifications. You can enable email alerts for updates or push notifications for mobile devices.")
                .item("Privacy & Security", "Control your privacy settings and security preferences. Enable two-factor authentication, manage connected devices, review active sessions, and configure data sharing preferences. You can also download your data or delete your account.")
                .item("Billing & Subscription", "View your current plan, payment history, and upcoming invoices. Update your payment method, change your subscription tier, or cancel your subscription.")
                .open(self.open.clone())
                .on_toggle(cx.listener(|this, ix: &usize, _, cx| {
                    if let Some(pos) = this.open.iter().position(|open| open == ix) {
                        this.open.remove(pos);
                    } else {
                        this.open.push(*ix);
                    }
                    cx.notify();
                })),
        )
    }
}
