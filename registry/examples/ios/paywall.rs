//! Paywall
//!
//! Pick a plan and subscribe, or restore an earlier purchase. The demo store answers in place of the
//! App Store until you install `AppStore`. Tap Upgrade to open it again.
//! @order 16

use gpui::{div, prelude::*, Context, Entity, Window};

use crate::icons::{INBOX, SEND, STAR};
use crate::ios::kit::{grouped_background, safe_area, system};
use crate::ios::list::{List, ListRow, ListSection};
use crate::ios::paywall::Paywall;
use crate::theme::ActiveTheme;
use crate::ui::payments::{owns, revoke, PurchaseFlow};

const PLANS: [&str; 2] = ["pro.yearly", "pro.monthly"];

pub struct InboxPro {
    open: bool,
    flow: Option<Entity<PurchaseFlow>>,
}

impl Default for InboxPro {
    fn default() -> Self {
        Self { open: true, flow: None }
    }
}

impl Render for InboxPro {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let flow = match &self.flow {
            Some(flow) => flow.clone(),
            None => {
                // Sells through whatever store the app installed with `payments::init`, or the
                // demo store when there is none.
                let flow = cx.new(|cx| PurchaseFlow::new(PLANS, cx));
                cx.observe(&flow, |_, _, cx| cx.notify()).detach();
                self.flow = Some(flow.clone());
                flow
            }
        };
        let pro = PLANS.iter().any(|id| owns(id, cx));
        let open = cx.listener(|this, _: &(), _, cx| {
            this.open = true;
            cx.notify();
        });
        let reset = cx.listener(|this, _: &(), _, cx| {
            for id in PLANS {
                revoke(id, cx);
            }
            if let Some(flow) = this.flow.clone() {
                flow.update(cx, |flow, cx| flow.load(cx));
            }
            cx.notify();
        });
        let close = cx.listener(|this, _: &(), _, cx| {
            this.open = false;
            cx.notify();
        });

        let upgrade = if pro {
            ListRow::new("pro", "Inbox Pro is on")
                .subtitle("Tap to forget the demo purchase")
                .icon(STAR, system::indigo())
                .on_click(move |_, w, cx| reset(&(), w, cx))
        } else {
            ListRow::new("pro", "Upgrade to Inbox Pro")
                .subtitle("Unlimited snoozes and more")
                .icon(STAR, system::indigo())
                .chevron(true)
                .on_click(move |_, w, cx| open(&(), w, cx))
        };

        div()
            .id("inbox-pro")
            .size_full()
            .bg(grouped_background(cx.theme()))
            .pt(safe_area(window, cx).top)
            .child(
                List::new()
                    .section(ListSection::new().row(upgrade))
                    .section(
                        ListSection::new()
                            .row(ListRow::new("inbox", "Inbox").icon(INBOX, system::blue()).value("12").chevron(true))
                            .row(ListRow::new("sent", "Sent").icon(SEND, system::blue()).chevron(true)),
                    ),
            )
            .child(
                Paywall::new("inbox-pro-paywall", self.open, flow)
                    .title("Inbox Pro")
                    .description("Snooze without limits, schedule sends and search every message you've ever had.")
                    .benefit("Unlimited snoozes")
                    .benefit("Schedule send")
                    .benefit("Search all your mail")
                    .terms_url("https://ui.hyuskui.com/docs/ios/paywall")
                    .privacy_url("https://ui.hyuskui.com/docs/ios/paywall")
                    .on_close(move |w, cx| close(&(), w, cx)),
            )
    }
}
