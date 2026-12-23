//! Paywall
//!
//! Pick a plan and subscribe, or restore an earlier purchase. The demo store answers in place of
//! Google Play until you install `PlayStore`. Tap the star to open it again.
//! @order 14

use gpui::{div, prelude::*, Context, Entity, Window};

use crate::android::kit::symbols;
use crate::android::list::{List, ListGroup, ListItem};
use crate::android::navigation_bar::{NavigationBar, NavigationItem};
use crate::android::paywall::Paywall;
use crate::android::top_app_bar::{page_background, TopAppBar};
use crate::ui::payments::{owns, revoke, PurchaseFlow};

const PLANS: [&str; 2] = ["pro.yearly", "pro.monthly"];

const MESSAGES: [(&str, &str, &str, &str); 6] = [
    ("A", "Ana Ruiz", "Lease renewal, two questions", "9:24"),
    ("T", "Theo Park", "Photos from Saturday", "8:51"),
    ("C", "City Library", "Your hold is ready to pick up", "8:02"),
    ("M", "Mina Sol", "Dinner on Thursday?", "Yesterday"),
    ("R", "Rail Pass", "Receipt for your trip", "Yesterday"),
    ("O", "Omar Haddad", "Draft of the talk", "Tue"),
];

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
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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

        let mut group = ListGroup::new();
        if pro {
            let reset = cx.listener(|this, _: &(), _, cx| {
                for id in PLANS {
                    revoke(id, cx);
                }
                if let Some(flow) = this.flow.clone() {
                    flow.update(cx, |flow, cx| flow.load(cx));
                }
                cx.notify();
            });
            group = group.item(
                ListItem::new("pro", "Inbox Pro is on")
                    .supporting("Tap to forget the demo purchase")
                    .on_click(move |w, cx| reset(&(), w, cx)),
            );
        }
        for (ix, (initial, name, preview, time)) in MESSAGES.into_iter().enumerate() {
            group = group.item(ListItem::new(("message", ix), name).avatar(initial).supporting(preview).trailing_text(time));
        }
        let open = cx.listener(|this, _: &(), _, cx| {
            this.open = true;
            cx.notify();
        });
        let close = cx.listener(|this, _: &(), _, cx| {
            this.open = false;
            cx.notify();
        });

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(page_background(cx))
            .child(
                div().flex_1().min_h_0().child(
                    TopAppBar::new("inbox", "Inbox")
                        .action("upgrade", if pro { symbols::STAR_FILLED } else { symbols::STAR }, move |w, cx| {
                            open(&(), w, cx)
                        })
                        .child(List::new().group(group)),
                ),
            )
            .child(
                NavigationBar::new("tabs")
                    .item(NavigationItem::new(symbols::INBOX, symbols::INBOX_FILLED, "Inbox"))
                    .item(NavigationItem::new(symbols::STAR, symbols::STAR_FILLED, "Starred"))
                    .item(NavigationItem::new(symbols::SCHEDULE, symbols::SCHEDULE_FILLED, "Snoozed"))
                    .item(NavigationItem::new(symbols::PERSON, symbols::PERSON_FILLED, "Profile")),
            )
            .child(
                Paywall::new("inbox-pro", self.open, flow)
                    .title("Inbox Pro")
                    .description("Snooze without limits, schedule sends and search every message you've ever had.")
                    .benefit("Unlimited snoozes")
                    .benefit("Schedule send")
                    .benefit("Search all your mail")
                    .on_close(move |w, cx| close(&(), w, cx)),
            )
    }
}
