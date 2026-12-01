use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::accordion::Accordion;

pub struct Faq {
    open: Option<usize>,
}

impl Default for Faq {
    fn default() -> Self {
        Self { open: Some(0) }
    }
}

impl Render for Faq {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // shadcn's preview keeps the accordion at its top edge while items open and close.
        div().w(px(384.0)).min_h(px(220.0)).child(
            Accordion::new("accordion-demo")
                .item("What are your shipping options?", "We offer standard (5-7 days), express (2-3 days), and overnight shipping. Free shipping on international orders.")
                .item("What is your return policy?", "Returns accepted within 30 days. Items must be unused and in original packaging. Refunds processed within 5-7 business days.")
                .item("How can I contact customer support?", "Reach us via email, live chat, or phone. We respond within 24 hours during business days.")
                .open(self.open)
                .on_toggle(cx.listener(|this, ix: &usize, _, cx| {
                    // One item open at a time; clicking the open one closes it.
                    this.open = if this.open == Some(*ix) { None } else { Some(*ix) };
                    cx.notify();
                })),
        )
    }
}
