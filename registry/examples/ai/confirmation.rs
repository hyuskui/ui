//! Confirmation
//!
//! Asks the user to approve a tool call before the agent runs it. The request waits as a card
//! with Deny and Approve, then becomes a trace row with the outcome.
//! @height 380

use std::time::Duration;

use gpui::{div, prelude::*, px, relative, Context, Task, Window};

use crate::icons::{icon, CIRCLE_CHECK, TERMINAL};
use crate::theme::ActiveTheme;
use crate::ui::bubble::{Bubble, BubbleAlign, BubbleVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::item::{Item, ItemSize, ItemVariant};
use crate::ui::message::{Message, MessageAlign};
use crate::ui::trace::{Trace, TraceCollapsible, TraceLine, TraceStatus};

/// After the decision the mock agent streams a word every 20ms, 600ms later.
const CHUNK: Duration = Duration::from_millis(20);
const ANSWER_DELAY: Duration = Duration::from_millis(600);

const QUESTION: &str = "Clean up the build folder.";
const REASONING: &str = "The build output lives in dist. Deleting it cannot be undone, so I should ask before I run the command.";
const COMMAND: &str = "rm -rf dist";
const APPROVED: &str = "Removed the dist folder.";
const DENIED: &str = "Okay, I left the dist folder in place.";

#[derive(Clone, Copy, PartialEq)]
enum Approval {
    /// Waiting on the user.
    Requested,
    /// Approved; the command is running.
    Running,
    Ran,
    Denied,
}

/// Opens on the request already waiting, so Deny and Approve are the first thing to try.
pub struct ConfirmationPattern {
    /// The reader's choice for the reasoning row, closed until opened.
    reasoning_open: bool,
    approval: Approval,
    /// Words of the reply shown so far.
    words: usize,
    stream: Option<Task<()>>,
}

impl Default for ConfirmationPattern {
    fn default() -> Self {
        Self { reasoning_open: false, approval: Approval::Requested, words: 0, stream: None }
    }
}

impl ConfirmationPattern {
    /// The second turn, sent automatically once the user decides.
    fn decide(&mut self, approved: bool, cx: &mut Context<Self>) {
        self.approval = if approved { Approval::Running } else { Approval::Denied };
        let reply = if approved { APPROVED } else { DENIED };
        self.stream = Some(cx.spawn(async move |this, cx| {
            if approved {
                cx.background_executor().timer(CHUNK).await;
                if this.update(cx, |this, cx| { this.approval = Approval::Ran; cx.notify(); }).is_err() {
                    return;
                }
            }
            cx.background_executor().timer(ANSWER_DELAY).await;
            for _ in 0..reply.split_inclusive(' ').count() {
                cx.background_executor().timer(CHUNK).await;
                if this.update(cx, |this, cx| { this.words += 1; cx.notify(); }).is_err() {
                    return;
                }
            }
        }));
        cx.notify();
    }
}

impl Render for ConfirmationPattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let fg = theme.foreground;

        let reasoning_row = TraceCollapsible::new(
            "thought",
            self.reasoning_open,
            TraceLine::new("reasoning", "Thought").icon(CIRCLE_CHECK),
        )
        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
            this.reasoning_open = *open;
            cx.notify();
        }))
        .child(REASONING);

        let tool = match self.approval {
            // A pending approval is a prompt, not activity, so it is a card rather than a trace row.
            Approval::Requested => Item::new(format!("Run {COMMAND}?"))
                .description("The command runs in this project.")
                .variant(ItemVariant::Outline)
                .size(ItemSize::Compact)
                .radius(px(18.0))
                .media(icon(TERMINAL).text_color(fg))
                .actions(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            Button::new("deny", "Deny")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Compact)
                                .rounded_full()
                                .on_click(cx.listener(|this, _, _, cx| this.decide(false, cx))),
                        )
                        .child(
                            Button::new("approve", "Approve")
                                .size(ButtonSize::Compact)
                                .rounded_full()
                                .on_click(cx.listener(|this, _, _, cx| this.decide(true, cx))),
                        ),
                )
                .into_any_element(),
            outcome => {
                let (verb, status) = match outcome {
                    Approval::Running => ("Running", TraceStatus::Running),
                    Approval::Ran => ("Ran", TraceStatus::Done),
                    _ => ("Denied", TraceStatus::Done),
                };
                Trace::new()
                    .child(TraceLine::new("command", format!("{verb} {COMMAND}")).icon(TERMINAL).status(status))
                    .into_any_element()
            }
        };
        let reply = if self.approval == Approval::Denied { DENIED } else { APPROVED };
        let reply: String = reply.split_inclusive(' ').take(self.words).collect();

        div()
            .w(px(384.0))
            .min_h(px(288.0))
            .flex()
            .flex_col()
            .gap_4()
            .py_6()
            .text_sm()
            .child(
                Message::new()
                    .align(MessageAlign::End)
                    .child(Bubble::new("question").align(BubbleAlign::End).variant(BubbleVariant::Muted).child(QUESTION)),
            )
            .child(
                Message::new().child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .w_full()
                        .child(Trace::new().child(reasoning_row))
                        .child(tool)
                        .when(!reply.is_empty(), |this| {
                            this.child(div().line_height(relative(1.4286)).text_color(fg).child(reply))
                        }),
                ),
            )
    }
}
