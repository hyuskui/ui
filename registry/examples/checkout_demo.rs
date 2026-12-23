use std::rc::Rc;

use gpui::{div, prelude::*, px, Context, Entity, Window};

use crate::theme::ActiveTheme;
use crate::ui::checkout::Checkout;
use crate::ui::payments::{revoke, DemoAnswer, DemoStore, PurchaseFlow};
use crate::ui::toggle::ToggleVariant;
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupMode};

const ANSWERS: [(DemoAnswer, &str); 4] = [
    (DemoAnswer::Purchased, "Paid"),
    (DemoAnswer::Declined, "Declined"),
    (DemoAnswer::Pending, "Processing"),
    (DemoAnswer::Unavailable, "Offline"),
];

/// The demo store stands in for Stripe here; `payments::init(StripeCheckout::new(...), cx)` in a
/// real app. The buttons below choose how it answers.
#[derive(Default)]
pub struct UpgradeCheckout {
    store: Option<DemoStore>,
    flow: Option<Entity<PurchaseFlow>>,
}

impl Render for UpgradeCheckout {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let store = self.store.get_or_insert_with(|| DemoStore::new().in_browser()).clone();
        let flow = match &self.flow {
            Some(flow) => flow.clone(),
            None => {
                let shared = store.clone();
                let flow = cx.new(|cx| PurchaseFlow::with_store(Rc::new(shared), ["pro.yearly", "pro.monthly"], cx));
                cx.observe(&flow, |_, _, cx| cx.notify()).detach();
                self.flow = Some(flow.clone());
                flow
            }
        };
        let answer = ANSWERS.iter().position(|(answer, _)| *answer == store.answer()).unwrap_or(0);
        let mut answers = ToggleGroup::new("checkout-answer", ToggleGroupMode::Single)
            .variant(ToggleVariant::Outline)
            .selected([answer]);
        for (_, label) in ANSWERS {
            answers = answers.item(label);
        }

        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(16.0))
            .child(
                Checkout::new("upgrade-checkout", flow.clone())
                    .title("Upgrade to Pro")
                    .description("Unlimited snoozes, scheduled sends and search across all your mail.")
                    .on_done({
                        let flow = flow.downgrade();
                        move |_, cx| {
                            // Starts the demo over: forget the purchase and load the plans again.
                            revoke("pro.yearly", cx);
                            revoke("pro.monthly", cx);
                            flow.update(cx, |flow, cx| flow.load(cx)).ok();
                        }
                    }),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child("Stripe answers")
                    .child(answers.on_change(cx.listener(move |this, picked: &Vec<usize>, _, cx| {
                        if let (Some(store), Some(&ix)) = (this.store.as_ref(), picked.first()) {
                            store.set_answer(ANSWERS[ix].0);
                        }
                        if let Some(flow) = this.flow.clone() {
                            flow.update(cx, |flow, cx| flow.load(cx));
                        }
                        cx.notify();
                    }))),
            )
    }
}
