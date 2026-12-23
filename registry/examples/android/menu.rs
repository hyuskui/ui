//! Menu
//!
//! A short list of choices that opens from the button that asked for it. Sort the inbox, mark it
//! read or archive it from the "more" button.
//! @order 10

use gpui::{div, prelude::*, App, Context, Window};

use crate::android::kit::{colors, symbols};
use crate::android::list::{List, ListGroup, ListItem};
use crate::android::menu::{Menu, MenuItem};
use crate::android::navigation_bar::{NavigationBar, NavigationItem};
use crate::android::top_app_bar::{icon_button, page_background, TopAppBar};

const MESSAGES: [(&str, &str, &str, &str); 7] = [
    ("A", "Ana Ruiz", "Lease renewal, two questions", "9:24"),
    ("T", "Theo Park", "Photos from Saturday", "8:51"),
    ("C", "City Library", "Your hold is ready to pick up", "8:02"),
    ("M", "Mina Sol", "Dinner on Thursday?", "Yesterday"),
    ("R", "Rail Pass", "Receipt for your trip", "Yesterday"),
    ("O", "Omar Haddad", "Draft of the talk", "Tue"),
    ("B", "Bike Co-op", "Your tune-up is booked", "Mon"),
];

pub struct InboxMenu {
    open: bool,
    by_sender: bool,
    unread: usize,
    archived: bool,
}

impl Default for InboxMenu {
    fn default() -> Self {
        Self { open: true, by_sender: false, unread: 3, archived: false }
    }
}

/// A click handler that changes the inbox with `f`.
fn set(cx: &mut Context<InboxMenu>, f: fn(&mut InboxMenu)) -> impl Fn(&(), &mut Window, &mut App) + 'static {
    cx.listener(move |this, _: &(), _, cx| {
        f(this);
        cx.notify();
    })
}

impl Render for InboxMenu {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = colors(cx);
        let mut order: Vec<usize> = if self.archived { Vec::new() } else { (0..MESSAGES.len()).collect() };
        if self.by_sender {
            order.sort_by_key(|&ix| MESSAGES[ix].1);
        }
        let mut group = ListGroup::new();
        for ix in order {
            let (initial, name, preview, time) = MESSAGES[ix];
            group = group.item(
                ListItem::new(("message", ix), name).avatar(initial).supporting(preview).trailing_text(time),
            );
        }
        let (by_date, by_sender, read, archive) = (
            set(cx, |this| this.by_sender = false),
            set(cx, |this| this.by_sender = true),
            set(cx, |this| this.unread = 0),
            set(cx, |this| this.archived = true),
        );

        let menu = Menu::new(
            "inbox-menu",
            self.open,
            icon_button("more", symbols::MORE_VERT, c.on_surface_variant, |_, _| {}),
        )
        .item(MenuItem::new("Sort by date").selected(!self.by_sender).on_click(move |w, cx| by_date(&(), w, cx)))
        .item(MenuItem::new("Sort by sender").selected(self.by_sender).on_click(move |w, cx| by_sender(&(), w, cx)))
        .divider()
        .item(
            MenuItem::new("Mark all as read")
                .icon(symbols::CHECK)
                .disabled(self.unread == 0)
                .on_click(move |w, cx| read(&(), w, cx)),
        )
        .item(
            MenuItem::new("Archive all")
                .icon(symbols::ARCHIVE)
                .disabled(self.archived)
                .on_click(move |w, cx| archive(&(), w, cx)),
        )
        .item(MenuItem::new("Settings").icon(symbols::SETTINGS))
        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
            this.open = *open;
            cx.notify();
        }));

        let inbox = NavigationItem::new(symbols::INBOX, symbols::INBOX_FILLED, "Inbox");
        let inbox = if self.unread > 0 { inbox.badge(self.unread.to_string()) } else { inbox };
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(page_background(cx))
            .child(
                div().flex_1().min_h_0().child(
                    TopAppBar::new("inbox", "Inbox")
                        .action("search", symbols::SEARCH, |_, _| {})
                        .action_element(menu)
                        .child(List::new().group(group)),
                ),
            )
            .child(
                NavigationBar::new("tabs")
                    .item(inbox)
                    .item(NavigationItem::new(symbols::STAR, symbols::STAR_FILLED, "Starred"))
                    .item(NavigationItem::new(symbols::SCHEDULE, symbols::SCHEDULE_FILLED, "Snoozed"))
                    .item(NavigationItem::new(symbols::PERSON, symbols::PERSON_FILLED, "Profile")),
            )
    }
}
