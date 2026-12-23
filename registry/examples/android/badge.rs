//! Badge
//!
//! A dot for something new, or a count. Open a tab to clear its badge.
//! @order 13

use gpui::{div, prelude::*, Context, Window};

use crate::android::badge::Badge;
use crate::android::kit::symbols;
use crate::android::list::{List, ListGroup, ListItem};
use crate::android::navigation_bar::{NavigationBar, NavigationItem};
use crate::android::top_app_bar::{page_background, TopAppBar};

const MESSAGES: [(&str, &str, &str, &str); 7] = [
    ("A", "Ana Ruiz", "Lease renewal, two questions", "9:24"),
    ("T", "Theo Park", "Photos from Saturday", "8:51"),
    ("C", "City Library", "Your hold is ready to pick up", "8:02"),
    ("M", "Mina Sol", "Dinner on Thursday?", "Yesterday"),
    ("R", "Rail Pass", "Receipt for your trip", "Yesterday"),
    ("O", "Omar Haddad", "Draft of the talk", "Tue"),
    ("B", "Bike Co-op", "Your tune-up is booked", "Mon"),
];

pub struct InboxBadges {
    tab: usize,
    /// Unread in the inbox, new stars, and whether a snoozed message has come back.
    unread: usize,
    starred: usize,
    snoozed_back: bool,
}

impl Default for InboxBadges {
    fn default() -> Self {
        Self { tab: 0, unread: 3, starred: 1200, snoozed_back: true }
    }
}

impl Render for InboxBadges {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut group = ListGroup::new();
        for (ix, (initial, name, preview, time)) in MESSAGES.into_iter().enumerate() {
            group = group.item(
                ListItem::new(("message", ix), name).avatar(initial).supporting(preview).trailing_text(time),
            );
        }
        let count = |n: usize| (n > 0).then(|| Badge::count(n, 999));
        let tabs = [
            NavigationItem::new(symbols::INBOX, symbols::INBOX_FILLED, "Inbox"),
            NavigationItem::new(symbols::STAR, symbols::STAR_FILLED, "Starred"),
            NavigationItem::new(symbols::SCHEDULE, symbols::SCHEDULE_FILLED, "Snoozed"),
            NavigationItem::new(symbols::PERSON, symbols::PERSON_FILLED, "Profile"),
        ];
        let badges = [count(self.unread), count(self.starred), self.snoozed_back.then(Badge::dot), None];
        let mut bar = NavigationBar::new("tabs").selected(self.tab).on_select(cx.listener(|this, tab: &usize, _, cx| {
            this.tab = *tab;
            match tab {
                0 => this.unread = 0,
                1 => this.starred = 0,
                2 => this.snoozed_back = false,
                _ => {}
            }
            cx.notify();
        }));
        for (item, badge) in tabs.into_iter().zip(badges) {
            bar = bar.item(match badge {
                Some(badge) => item.with_badge(badge),
                None => item,
            });
        }

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(page_background(cx))
            .child(
                div().flex_1().min_h_0().child(
                    TopAppBar::new("inbox", "Inbox")
                        .action("search", symbols::SEARCH, |_, _| {})
                        .child(List::new().group(group)),
                ),
            )
            .child(bar)
    }
}
