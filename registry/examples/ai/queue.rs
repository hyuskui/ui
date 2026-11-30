//! Queue
//!
//! A to-do list the agent works through, split into what is left and what is done. Click a circle
//! to finish an item yourself, or hover one and press X to drop it.
//! @height 400

use std::time::Duration;

use gpui::{div, prelude::*, px, Context, FontWeight, Task, Window};

use crate::icons::{icon, CHECK, CIRCLE_CHECK, X};
use crate::theme::ActiveTheme;
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};

/// How often the agent finishes an item, and how long the empty queue stays up before it refills.
const STEP: Duration = Duration::from_millis(1800);
const HOLD: Duration = Duration::from_millis(4000);
/// Hover group shared by a row and its remove button.
const ROW: &str = "queue-row";

const ITEMS: [&str; 6] = [
    "Read the existing settings page",
    "Add a notifications section",
    "Wire the email toggle to the API",
    "Show a toast when settings save",
    "Write tests for the new section",
    "Update the changelog",
];

/// A queue the agent drains one item at a time; when it runs dry it refills.
#[derive(Default)]
pub struct QueuePattern {
    /// Indexes into `ITEMS`, so each row keeps its element id as it moves between sections.
    remaining: Vec<usize>,
    done: Vec<usize>,
    ticker: Option<Task<()>>,
}

impl QueuePattern {
    fn refill(&mut self) {
        self.remaining = (0..ITEMS.len()).collect();
        self.done.clear();
    }

    fn complete(&mut self, item: usize) {
        self.remaining.retain(|&ix| ix != item);
        self.done.push(item);
    }
}

impl Render for QueuePattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.ticker.is_none() {
            self.refill();
            self.ticker = Some(cx.spawn(async move |this, cx| loop {
                cx.background_executor().timer(STEP).await;
                let left = this.update(cx, |this, cx| {
                    if let Some(&next) = this.remaining.first() {
                        this.complete(next);
                        cx.notify();
                    }
                    this.remaining.len()
                });
                match left {
                    Err(_) => break,
                    Ok(0) => {
                        cx.background_executor().timer(HOLD).await;
                        if this.update(cx, |this, cx| { this.refill(); cx.notify(); }).is_err() {
                            break;
                        }
                    }
                    Ok(_) => {}
                }
            }));
        }

        let theme = cx.theme();
        let (muted_fg, fg, border, row_hover) =
            (theme.muted_foreground, theme.foreground, theme.border, theme.accent.opacity(0.5));

        let heading = |label: &'static str, count: usize| {
            div()
                .flex()
                .items_center()
                .gap_2()
                .px_2()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(muted_fg)
                .child(label)
                .child(Badge::new(count.to_string()).variant(BadgeVariant::Secondary))
        };

        let remaining = self.remaining.iter().map(|&item| {
            let circle = div()
                .id(("complete", item))
                .flex_none()
                .size(px(16.0))
                .rounded_full()
                .border_1()
                .border_color(border)
                .cursor_pointer()
                .hover(move |style| style.border_color(fg))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.complete(item);
                    cx.notify();
                }));
            let remove = Button::new(("remove", item), "")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Xs)
                .icon_only()
                .leading(icon(X).size(px(14.0)).text_color(muted_fg))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.remaining.retain(|&ix| ix != item);
                    cx.notify();
                }));
            div()
                .id(("remaining", item))
                .group(ROW)
                .flex()
                .items_center()
                .gap_3()
                .h(px(32.0))
                .px_2()
                .rounded_md()
                .hover(move |style| style.bg(row_hover))
                .child(circle)
                .child(div().flex_1().min_w_0().truncate().text_color(fg).child(ITEMS[item]))
                // Hidden until the row is hovered, so the list reads as text first.
                .child(div().opacity(0.0).group_hover(ROW, |style| style.opacity(1.0)).child(remove))
        });

        let done = self.done.iter().map(|&item| {
            div()
                .id(("done", item))
                .flex()
                .items_center()
                .gap_3()
                .h(px(32.0))
                .px_2()
                .child(icon(CIRCLE_CHECK).text_color(muted_fg))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_color(muted_fg)
                        .line_through()
                        .child(ITEMS[item]),
                )
        });

        let empty = |text: &'static str| {
            div()
                .flex()
                .items_center()
                .gap_2()
                .h(px(32.0))
                .px_2()
                .text_color(muted_fg)
                .child(icon(CHECK).size(px(14.0)).text_color(muted_fg))
                .child(text)
        };

        div().w(px(440.0)).h(px(360.0)).child(
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_3()
                .p_2()
                .rounded_lg()
                .border_1()
                .border_color(border)
                .bg(theme.card)
                .text_sm()
                .child(div().pt_1().child(heading("Remaining", self.remaining.len())))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .children(remaining)
                        .when(self.remaining.is_empty(), |this| this.child(empty("All caught up"))),
                )
                .child(div().h(px(1.0)).mx_2().bg(border))
                .child(heading("Done", self.done.len()))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .pb_1()
                        .children(done)
                        .when(self.done.is_empty(), |this| {
                            this.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .h(px(32.0))
                                    .px_2()
                                    .text_color(muted_fg)
                                    .child("Nothing yet"),
                            )
                        }),
                ),
        )
    }
}
