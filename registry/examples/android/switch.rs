//! Switch
//!
//! A notification settings page: the main switch in a filled row of its own, then switches with a
//! line saying what each does. Tap a row or its switch.
//! @order 6

use gpui::{prelude::*, Context, Window};

use crate::android::kit::symbols;
use crate::android::list::{List, ListGroup, ListItem};
use crate::android::switch::Switch;
use crate::android::top_app_bar::TopAppBar;

pub struct NotificationSwitches {
    /// Use notifications, new messages, mentions only, reminders, show content, wake screen.
    on: [bool; 6],
}

impl Default for NotificationSwitches {
    fn default() -> Self {
        Self { on: [true, true, false, true, true, false] }
    }
}

impl NotificationSwitches {
    fn row(&self, ix: usize, label: &'static str, supporting: Option<&'static str>, cx: &mut Context<Self>) -> ListItem {
        let on = self.on[ix];
        let id = ("notification-row", ix);
        let item = ListItem::new(id, label)
            .trailing(Switch::new(("notification-switch", ix), on).on_toggle(cx.listener(
                move |this, on: &bool, _, cx| {
                    this.on[ix] = *on;
                    cx.notify();
                },
            )))
            .on_click({
                let toggle = cx.listener(move |this, _: &(), _, cx| {
                    this.on[ix] = !this.on[ix];
                    cx.notify();
                });
                move |window, cx| toggle(&(), window, cx)
            });
        match supporting {
            Some(text) => item.supporting(text),
            None => item,
        }
    }
}

impl Render for NotificationSwitches {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        TopAppBar::new("notifications", "Notifications")
            .navigation(symbols::ARROW_BACK, |_, _| {})
            .child(
                List::new()
                    .group(ListGroup::new().item(self.row(0, "Use notifications", None, cx).selected(true)))
                    .group(
                        ListGroup::new()
                            .item(self.row(1, "New messages", Some("Sound and vibration"), cx))
                            .item(self.row(2, "Mentions only", Some("Skip everything else"), cx))
                            .item(self.row(3, "Reminders", Some("For messages you snoozed"), cx)),
                    )
                    .group(
                        ListGroup::new()
                            .item(self.row(4, "Show content when locked", Some("Names and previews"), cx))
                            .item(self.row(5, "Wake screen", None, cx)),
                    )
                    .group(
                        ListGroup::new().item(
                            ListItem::new("managed", "Managed by your work profile")
                                .supporting("Turned on by your organization")
                                .trailing(Switch::new("managed-switch", true).disabled(true)),
                        ),
                    ),
            )
    }
}
