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
        div().w(px(420.0)).child(
            Accordion::new("faq")
                .item(
                    "Can more than one item be open?",
                    "Your view decides. The accordion only reports which header was clicked.",
                )
                .item(
                    "Is it styled?",
                    "Yes. It reads its colors from your theme, so it matches the other components.",
                )
                .item(
                    "Is it animated?",
                    "The panel slides open and the chevron turns, on the same spring.",
                )
                .open(self.open)
                .on_toggle(cx.listener(|this, ix: &usize, _, cx| {
                    // One item open at a time; clicking the open one closes it.
                    this.open = if this.open == Some(*ix) { None } else { Some(*ix) };
                    cx.notify();
                })),
        )
    }
}
