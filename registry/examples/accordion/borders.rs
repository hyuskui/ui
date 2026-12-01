//! Borders
//!
//! Frame the accordion in a rounded, bordered box and pad its items, so the dividers still run edge to edge.
//! @order 4
//! @height 300

use gpui::{div, prelude::*, px, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::accordion::Accordion;

pub struct AccordionBorders {
    open: Option<usize>,
}

impl Default for AccordionBorders {
    fn default() -> Self {
        Self { open: Some(0) }
    }
}

impl Render for AccordionBorders {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        // shadcn's preview keeps the accordion at its top edge while items open and close.
        div().w(px(384.0)).min_h(px(220.0)).child(
            div().rounded(theme.radius_lg()).border_1().border_color(theme.border).child(
                Accordion::new("accordion-borders")
                .item("How does billing work?", "We offer monthly and annual subscription plans. Billing is charged at the beginning of each cycle, and you can cancel anytime. All plans include automatic backups, 24/7 support, and unlimited team members.")
                .item("Is my data secure?", "Yes. We use end-to-end encryption, SOC 2 Type II compliance, and regular third-party security audits. All data is encrypted at rest and in transit using industry-standard protocols.")
                .item("What integrations do you support?", "We integrate with 500+ popular tools including Slack, Zapier, Salesforce, HubSpot, and more. You can also build custom integrations using our REST API and webhooks.")
                .open(self.open)
                .item_padding_x(px(16.0))
                .on_toggle(cx.listener(|this, ix: &usize, _, cx| {
                    // One item open at a time; clicking the open one closes it.
                    this.open = if this.open == Some(*ix) { None } else { Some(*ix) };
                    cx.notify();
                })),
            ),
        )
    }
}
