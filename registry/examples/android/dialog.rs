//! Dialog
//!
//! Only for decisions that must interrupt. The safe choice comes first. Tap a message to ask again.
//! @order 5

use gpui::{div, prelude::*, Context, Window};

use crate::android::dialog::Dialog;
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

pub struct DeleteMessage {
    messages: Vec<usize>,
    /// The message waiting for an answer.
    asking: Option<usize>,
    /// The last message asked about, so the dialog keeps its text while it fades out.
    shown: usize,
}

impl Default for DeleteMessage {
    fn default() -> Self {
        Self { messages: (0..MESSAGES.len()).collect(), asking: Some(0), shown: 0 }
    }
}

impl Render for DeleteMessage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut group = ListGroup::new();
        for &ix in &self.messages {
            let (initial, name, preview, time) = MESSAGES[ix];
            let ask = cx.listener(move |this, _: &(), _, cx| {
                this.asking = Some(ix);
                this.shown = ix;
                cx.notify();
            });
            group = group.item(
                ListItem::new(("message", ix), name)
                    .avatar(initial)
                    .supporting(preview)
                    .trailing_text(time)
                    .on_click(move |window, cx| ask(&(), window, cx)),
            );
        }
        let asking = self.asking;
        let preview = MESSAGES[self.shown].2;
        let this = cx.entity();
        let cancel = move |_: &mut Window, cx: &mut gpui::App| {
            this.update(cx, |this, cx| {
                this.asking = None;
                cx.notify();
            })
        };
        let delete = cx.listener(move |this, _: &(), _, cx| {
            if let Some(ix) = this.asking.take() {
                this.messages.retain(|&m| m != ix);
            }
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
                        .action("search", symbols::SEARCH, |_, _| {})
                        .child(List::new().group(group)),
                ),
            )
            .child(tabs())
            .child(
                Dialog::new("delete-message", asking.is_some())
                    .icon(symbols::DELETE)
                    .headline("Delete message?")
                    .body(format!(
                        "\u{201c}{preview}\u{201d} will be deleted from all your devices. You can\u{2019}t undo this."
                    ))
                    .action("Cancel", cancel.clone())
                    .action("Delete", move |window, cx| delete(&(), window, cx))
                    .on_dismiss(cancel),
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
