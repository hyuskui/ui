//! Multiple
//!
//! Keep a list of open items instead of one, so several can stay open at once.
//! @order 1

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::accordion::Accordion;

pub struct AccordionMultiple {
    open: Vec<usize>,
}

impl Default for AccordionMultiple {
    fn default() -> Self {
        Self { open: vec![0, 1] }
    }
}

impl Render for AccordionMultiple {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(420.0)).child(
            Accordion::new("accordion-multiple")
                .item("Notifications", "Choose which builds and deploys send you a message.")
                .item("Privacy", "Decide who can see your projects and activity.")
                .item("Billing", "Update your plan, payment method and invoices.")
                .open(self.open.clone())
                .on_toggle(cx.listener(|this, ix: &usize, _, cx| {
                    match this.open.iter().position(|open| open == ix) {
                        Some(pos) => {
                            this.open.remove(pos);
                        }
                        None => this.open.push(*ix),
                    }
                    cx.notify();
                })),
        )
    }
}
