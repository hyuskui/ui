//! Swipe to Dismiss
//!
//! Swipe a message to the left: an archive action pulls out from the edge. Let go to archive it,
//! and Undo waits in a snackbar.
//! @order 7

use std::time::Duration;

use gpui::{div, prelude::*, px, Context, Task, Window};

use crate::android::kit::{safe_area, symbols};
use crate::android::list::{List, ListGroup, ListItem};
use crate::android::navigation_bar::{NavigationBar, NavigationItem};
use crate::android::swipe_to_dismiss::{Snackbar, SwipeToDismiss};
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

pub struct ArchiveMessages {
    messages: Vec<usize>,
    /// The last archived message and where it was, for Undo.
    archived: Option<(usize, usize)>,
    hide_snackbar: Option<Task<()>>,
}

impl Default for ArchiveMessages {
    fn default() -> Self {
        Self { messages: (0..MESSAGES.len()).collect(), archived: None, hide_snackbar: None }
    }
}

impl ArchiveMessages {
    fn archive(&mut self, ix: usize, cx: &mut Context<Self>) {
        if let Some(position) = self.messages.iter().position(|&m| m == ix) {
            self.messages.remove(position);
            self.archived = Some((position, ix));
            // The snackbar waits four seconds for Undo.
            self.hide_snackbar = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(Duration::from_secs(4)).await;
                this.update(cx, |this, cx| {
                    this.archived = None;
                    cx.notify();
                })
                .ok();
            }));
            cx.notify();
        }
    }

    fn undo(&mut self, cx: &mut Context<Self>) {
        if let Some((position, ix)) = self.archived.take() {
            self.messages.insert(position.min(self.messages.len()), ix);
            self.hide_snackbar = None;
            cx.notify();
        }
    }
}

impl Render for ArchiveMessages {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut group = ListGroup::new();
        for &ix in &self.messages {
            let (initial, name, preview, time) = MESSAGES[ix];
            let archive = cx.listener(move |this, _: &(), _, cx| this.archive(ix, cx));
            group = group.item(
                SwipeToDismiss::new(
                    ("swipe", ix),
                    ListItem::new(("message", ix), name)
                        .avatar(initial)
                        .supporting(preview)
                        .trailing_text(time)
                        .on_click(|_, _| {}),
                    symbols::ARCHIVE,
                )
                .on_dismiss(move |window, cx| archive(&(), window, cx)),
            );
        }
        // 16dp above the 64dp navigation bar.
        let snackbar_bottom = safe_area(window, cx).bottom + px(64.0 + 16.0);
        let undo = cx.listener(|this, _: &(), _, cx| this.undo(cx));

        div()
            .relative()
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
            .when(self.archived.is_some(), |this| {
                this.child(
                    div()
                        .absolute()
                        .left(px(16.0))
                        .right(px(16.0))
                        .bottom(snackbar_bottom)
                        .child(
                            Snackbar::new("Message archived")
                                .action("Undo", move |window, cx| undo(&(), window, cx)),
                        ),
                )
            })
    }
}

fn tabs() -> NavigationBar {
    NavigationBar::new("tabs")
        .item(NavigationItem::new(symbols::INBOX, symbols::INBOX_FILLED, "Inbox").badge("3"))
        .item(NavigationItem::new(symbols::STAR, symbols::STAR_FILLED, "Starred"))
        .item(NavigationItem::new(symbols::SCHEDULE, symbols::SCHEDULE_FILLED, "Snoozed"))
        .item(NavigationItem::new(symbols::PERSON, symbols::PERSON_FILLED, "Profile"))
}
