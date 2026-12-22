//! Navigation Bar
//!
//! Four places along the bottom. The one you're in gets its filled icon in a pill, and a badge counts
//! what's new. Tap Starred or Snoozed.
//! @order 3

use gpui::{div, prelude::*, Context, Window};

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

#[derive(Default)]
pub struct InboxNavigation {
    selected: usize,
}

impl Render for InboxNavigation {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (title, shown): (&str, &[usize]) = match self.selected {
            0 => ("Inbox", &[0, 1, 2, 3, 4, 5, 6]),
            1 => ("Starred", &[0, 3]),
            2 => ("Snoozed", &[2]),
            _ => ("Profile", &[]),
        };
        let mut group = ListGroup::new();
        for &ix in shown {
            let (initial, name, preview, time) = MESSAGES[ix];
            group = group.item(
                ListItem::new(("message", ix), name)
                    .avatar(initial)
                    .supporting(preview)
                    .trailing_text(time)
                    .on_click(|_, _| {}),
            );
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(page_background(cx))
            .child(
                div().flex_1().min_h_0().child(
                    TopAppBar::new(("inbox", self.selected), title)
                        .action("search", symbols::SEARCH, |_, _| {})
                        .child(List::new().group(group)),
                ),
            )
            .child(
                NavigationBar::new("tabs")
                    .item(NavigationItem::new(symbols::INBOX, symbols::INBOX_FILLED, "Inbox").badge("3"))
                    .item(NavigationItem::new(symbols::STAR, symbols::STAR_FILLED, "Starred"))
                    .item(NavigationItem::new(symbols::SCHEDULE, symbols::SCHEDULE_FILLED, "Snoozed"))
                    .item(NavigationItem::new(symbols::PERSON, symbols::PERSON_FILLED, "Profile"))
                    .selected(self.selected)
                    .on_select(cx.listener(|this, ix: &usize, _, cx| {
                        this.selected = *ix;
                        cx.notify();
                    })),
            )
    }
}
