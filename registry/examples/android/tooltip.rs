//! Tooltip
//!
//! Long-press an icon to see what it does: a plain tooltip names the search button, a rich one
//! explains the snooze icon. With a mouse, rest the pointer on them.
//! @order 11

use gpui::{div, prelude::*, Context, Window};

use crate::android::kit::{colors, symbols};
use crate::android::list::{List, ListGroup, ListItem};
use crate::android::navigation_bar::{NavigationBar, NavigationItem};
use crate::android::tooltip::Tooltip;
use crate::android::top_app_bar::{icon_button, page_background, TopAppBar};

const MESSAGES: [(&str, &str, &str, &str); 6] = [
    ("A", "Ana Ruiz", "Lease renewal, two questions", "9:24"),
    ("T", "Theo Park", "Photos from Saturday", "8:51"),
    ("C", "City Library", "Your hold is ready to pick up", "8:02"),
    ("R", "Rail Pass", "Receipt for your trip", "Yesterday"),
    ("O", "Omar Haddad", "Draft of the talk", "Tue"),
    ("B", "Bike Co-op", "Your tune-up is booked", "Mon"),
];

#[derive(Default)]
pub struct InboxTooltips {
    snooze_changed: bool,
}

impl Render for InboxTooltips {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = colors(cx);
        let change = cx.listener(|this, _: &(), _, cx| {
            this.snooze_changed = !this.snooze_changed;
            cx.notify();
        });
        let snoozed = ListItem::new("snoozed", "Mina Sol")
            .avatar("M")
            .supporting(if self.snooze_changed { "Back tomorrow at 8:00" } else { "Back on Monday at 8:00" })
            .trailing(
                Tooltip::rich(
                    "snooze-tip",
                    "Snoozed messages leave your inbox and come back at the time you picked.",
                    icon_button("snooze-icon", symbols::SNOOZE, c.on_surface_variant, |_, _| {}),
                )
                .subhead("Snoozed")
                .action("Change time", move |window, cx| change(&(), window, cx)),
            );
        let mut group = ListGroup::new().item(snoozed);
        for (ix, (initial, name, preview, time)) in MESSAGES.into_iter().enumerate() {
            group = group.item(
                ListItem::new(("message", ix), name).avatar(initial).supporting(preview).trailing_text(time),
            );
        }

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(page_background(cx))
            .child(
                div().flex_1().min_h_0().child(
                    TopAppBar::new("inbox", "Inbox")
                        .action_element(Tooltip::plain(
                            "search-tip",
                            "Search mail",
                            icon_button("search", symbols::SEARCH, c.on_surface_variant, |_, _| {}),
                        ))
                        .child(List::new().group(group)),
                ),
            )
            .child(
                NavigationBar::new("tabs")
                    .item(NavigationItem::new(symbols::INBOX, symbols::INBOX_FILLED, "Inbox").badge("3"))
                    .item(NavigationItem::new(symbols::STAR, symbols::STAR_FILLED, "Starred"))
                    .item(NavigationItem::new(symbols::SCHEDULE, symbols::SCHEDULE_FILLED, "Snoozed"))
                    .item(NavigationItem::new(symbols::PERSON, symbols::PERSON_FILLED, "Profile")),
            )
    }
}
