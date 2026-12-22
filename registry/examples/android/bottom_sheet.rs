//! Bottom Sheet
//!
//! Actions for one message. Drag the handle down, tap outside or press Back to close it; tap a
//! message to open it again.
//! @order 4

use gpui::{div, prelude::*, Context, Window};

use crate::android::bottom_sheet::BottomSheet;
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

pub struct MessageActions {
    /// The message whose actions are showing.
    open: Option<usize>,
    /// The last message shown, so the sheet keeps its title while it slides away.
    shown: usize,
}

impl Default for MessageActions {
    fn default() -> Self {
        Self { open: Some(0), shown: 0 }
    }
}

impl Render for MessageActions {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut group = ListGroup::new();
        for (ix, (initial, name, preview, time)) in MESSAGES.into_iter().enumerate() {
            let open = cx.listener(move |this, _: &(), _, cx| {
                this.open = Some(ix);
                this.shown = ix;
                cx.notify();
            });
            group = group.item(
                ListItem::new(("message", ix), name)
                    .avatar(initial)
                    .supporting(preview)
                    .trailing_text(time)
                    .on_click(move |window, cx| open(&(), window, cx)),
            );
        }
        let (_, name, preview, _) = MESSAGES[self.shown];
        let this = cx.entity();
        let close = move |_: &mut Window, cx: &mut gpui::App| {
            this.update(cx, |this, cx| {
                this.open = None;
                cx.notify();
            })
        };
        let action = |id: &'static str, icon: &'static [u8], label: &'static str| {
            ListItem::new(id, label).icon(icon).on_click(close.clone())
        };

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
            .child(tabs())
            .child(
                BottomSheet::new("message-actions", self.open.is_some())
                    .title(name)
                    .subtitle(preview)
                    .child(
                        ListGroup::new()
                            .item(action("star", symbols::STAR, "Star"))
                            .item(action("snooze", symbols::SCHEDULE, "Snooze"))
                            .item(action("share", symbols::SHARE_FILLED, "Share"))
                            .item(action("archive", symbols::ARCHIVE, "Archive"))
                            .item(action("delete", symbols::DELETE, "Delete")),
                    )
                    .on_dismiss(close),
            )
    }
}

fn tabs() -> NavigationBar {
    NavigationBar::new("tabs")
        .item(NavigationItem::new(symbols::INBOX, symbols::INBOX_FILLED, "Inbox").badge("3"))
        .item(NavigationItem::new(symbols::STAR, symbols::STAR_FILLED, "Starred"))
        .item(NavigationItem::new(symbols::SCHEDULE, symbols::SCHEDULE_FILLED, "Snoozed"))
        .item(NavigationItem::new(symbols::PERSON, symbols::PERSON_FILLED, "Profile"))
}
