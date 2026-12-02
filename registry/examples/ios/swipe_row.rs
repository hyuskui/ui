//! Swipe Row
//!
//! A Mail-style inbox. Swipe a message left for Archive and Delete; Delete removes it.
//! @order 6

use gpui::{div, prelude::*, px, Context, FontWeight, SharedString, Window};

use crate::icons::ARCHIVE;
use crate::ios::kit::{grouped_surface, system, text};
use crate::ios::swipe_row::{SwipeAction, SwipeRow};
use crate::theme::ActiveTheme;

pub struct Inbox {
    messages: Vec<(SharedString, SharedString, SharedString, &'static str)>,
}

impl Default for Inbox {
    fn default() -> Self {
        let message = |from: &str, subject: &str, preview: &str, time| {
            (from.to_string().into(), subject.to_string().into(), preview.to_string().into(), time)
        };
        Self {
            messages: vec![
                message("Maya Chen", "Design review notes", "Thanks for walking us through the new sheet…", "9:41"),
                message("GitHub", "[hyuskui/ui] CI passed", "All checks have passed on main.", "9:12"),
                message("Sam Ortiz", "Lunch Friday?", "There's a new ramen place by the office.", "Yesterday"),
                message("Figma", "You were mentioned", "Alex commented on iOS Kit: \"Love the tab bar\"", "Yesterday"),
                message("Priya", "Trip photos", "Uploaded the album, have a look when you can.", "Monday"),
            ],
        }
    }
}

impl Render for Inbox {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let surface = grouped_surface(theme);
        let (muted, border) = (theme.muted_foreground, theme.border);
        let inbox = cx.entity().downgrade();
        let rows = self.messages.iter().enumerate().map(|(ix, (from, subject, preview, time))| {
            let subject: SharedString = subject.clone();
            let inbox = inbox.clone();
            let content = div()
                .w_full()
                .px(px(16.0))
                .py(px(11.0))
                .bg(surface)
                .flex()
                .flex_col()
                .gap(px(1.0))
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .child(div().text_size(px(text::BODY)).font_weight(FontWeight::SEMIBOLD).child(from.clone()))
                        .child(div().text_size(px(text::SUBHEADLINE)).text_color(muted).child(*time)),
                )
                .child(div().text_size(px(text::SUBHEADLINE)).child(subject.clone()))
                .child(div().text_size(px(text::SUBHEADLINE)).text_color(muted).truncate().child(preview.clone()));
            div()
                .border_b(px(0.5))
                .border_color(border)
                .child(
                    SwipeRow::new(SharedString::from(format!("message-{subject}")), content)
                        .action(SwipeAction::new("Archive", system::purple(), |_, _| {}).icon(ARCHIVE))
                        .action(SwipeAction::delete(move |_, cx| {
                            inbox
                                .update(cx, |this, cx| {
                                    if ix < this.messages.len() {
                                        this.messages.remove(ix);
                                    }
                                    cx.notify();
                                })
                                .ok();
                        })),
                )
        });

        div()
            .id("inbox")
            .size_full()
            .overflow_y_scroll()
            .bg(surface)
            .pt(crate::ios::kit::safe_area(window, cx).top)
            .text_color(theme.foreground)
            .child(
                div()
                    .px(px(16.0))
                    .pt(px(12.0))
                    .pb(px(8.0))
                    .text_size(px(text::LARGE_TITLE))
                    .font_weight(FontWeight::BOLD)
                    .child("Inbox"),
            )
            .children(rows)
    }
}
