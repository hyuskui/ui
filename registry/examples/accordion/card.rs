//! Card
//!
//! Put the accordion inside a Card for a settings or FAQ panel.
//! @order 4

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
        div().w(px(420.0)).child(
            Card::new()
                .title("Subscription")
                .description("Answers to common billing questions.")
                .child(
                    Accordion::new("accordion-card")
                        .item("When am I charged?", "On the first day of each billing period.")
                        .item("Can I switch plans?", "Yes. Changes apply right away and are prorated.")
                        .open(self.open)
                        .on_toggle(cx.listener(|this, ix: &usize, _, cx| {
                            this.open = if this.open == Some(*ix) { None } else { Some(*ix) };
                            cx.notify();
                        })),
                ),
        )
    }
}
