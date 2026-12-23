//! Date Picker
//!
//! Snooze a message until a day you pick. Days before today can't be picked. Tap a message to
//! snooze it.
//! @order 8

use gpui::{div, prelude::*, Context, Window};

use crate::android::date_picker::{short_date, CivilDate, DatePicker};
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

pub struct SnoozeUntil {
    /// The message being snoozed.
    picking: Option<usize>,
    snoozed: [Option<CivilDate>; 7],
}

impl Default for SnoozeUntil {
    fn default() -> Self {
        Self { picking: Some(0), snoozed: [None; 7] }
    }
}

impl Render for SnoozeUntil {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let today = CivilDate::today();
        let mut group = ListGroup::new();
        for (ix, (initial, name, preview, time)) in MESSAGES.into_iter().enumerate() {
            let pick = cx.listener(move |this, _: &(), _, cx| {
                this.picking = Some(ix);
                cx.notify();
            });
            let item = ListItem::new(("message", ix), name).avatar(initial).on_click(move |w, cx| pick(&(), w, cx));
            group = group.item(match self.snoozed[ix] {
                Some(date) => item.supporting(format!("Snoozed until {}", short_date(date))).trailing_text(""),
                None => item.supporting(preview).trailing_text(time),
            });
        }
        let close = cx.listener(|this, _: &(), _, cx| {
            this.picking = None;
            cx.notify();
        });
        // It opens on the message's snooze date, or three days from now.
        let selected = self.picking.map(|ix| self.snoozed[ix].unwrap_or(today.add_days(3)));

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
            .child(
                NavigationBar::new("tabs")
                    .item(NavigationItem::new(symbols::INBOX, symbols::INBOX_FILLED, "Inbox").badge("3"))
                    .item(NavigationItem::new(symbols::STAR, symbols::STAR_FILLED, "Starred"))
                    .item(NavigationItem::new(symbols::SCHEDULE, symbols::SCHEDULE_FILLED, "Snoozed"))
                    .item(NavigationItem::new(symbols::PERSON, symbols::PERSON_FILLED, "Profile")),
            )
            .child(
                DatePicker::new("snooze-until", self.picking.is_some())
                    .title("Snooze until")
                    .selected(selected)
                    .selectable(move |day| day >= today)
                    .on_confirm(cx.listener(|this, date: &CivilDate, _, cx| {
                        if let Some(ix) = this.picking.take() {
                            this.snoozed[ix] = Some(*date);
                        }
                        cx.notify();
                    }))
                    .on_dismiss(move |window, cx| close(&(), window, cx)),
            )
    }
}
