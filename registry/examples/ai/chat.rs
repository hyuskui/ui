//! Chat
//!
//! A conversation with an agent. The reader asks, the agent shows the step it takes, then its reply
//! streams in while the thread stays pinned to the newest line.
//! @height 420

use std::time::Duration;

use gpui::{div, prelude::*, px, Context, ElementId, Task, Window};

use crate::icons::FILE_CODE;
use crate::theme::ActiveTheme;
use crate::ui::avatar::{Avatar, AvatarSize};
use crate::ui::bubble::{Bubble, BubbleAlign, BubbleVariant};
use crate::ui::message::{Message, MessageAlign};
use crate::ui::message_scroller::MessageScroller;
use crate::ui::trace::{Trace, TraceLine, TraceStatus};

/// Stand-ins for the agent: a beat before the question, the tool call, then one word per tick.
const ASK: Duration = Duration::from_millis(700);
const PICK_UP: Duration = Duration::from_millis(500);
const READ: Duration = Duration::from_millis(1500);
const WORD: Duration = Duration::from_millis(40);
const HOLD: Duration = Duration::from_millis(4000);

const HISTORY: [(bool, &str); 2] = [
    (true, "The tokenizer tests started failing on main this morning."),
    (
        false,
        "Two of them fail, both on input that ends in a comment. Want me to dig in?",
    ),
];

const QUESTION: &str = "Yes, find the cause and suggest a fix.";

const REPLY: &str = "The lexer stops at the last newline, so a comment on the final line never \
     reaches the token stream. In 'next_token', the comment branch scans for '\\n' and returns \
     'None' when it hits the end of input instead of emitting what it has read. Change that \
     branch to emit the comment when the input runs out, then add a test that ends in '// done' \
     with no trailing newline. Both failing cases pass with that change, and the rest of the \
     suite is unaffected because only the end-of-input path moves.";

#[derive(Clone, Copy, Default, PartialEq)]
enum Step {
    /// Only the earlier messages.
    #[default]
    Idle,
    Asked,
    /// The agent is reading the file.
    Reading,
    Answering,
}

#[derive(Default)]
pub struct ChatPattern {
    step: Step,
    /// Words of the reply shown so far.
    words: usize,
    /// Bumped on every restart, so a reader who scrolled up is brought back to the end.
    cycle: usize,
    ticker: Option<Task<()>>,
}

impl ChatPattern {
    fn set(&mut self, step: Step, cx: &mut Context<Self>) {
        self.step = step;
        cx.notify();
    }
}

impl Render for ChatPattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.ticker.is_none() {
            let words = REPLY.split(' ').count();
            self.ticker = Some(cx.spawn(async move |this, cx| loop {
                cx.background_executor().timer(ASK).await;
                if this.update(cx, |this, cx| this.set(Step::Asked, cx)).is_err() {
                    break;
                }
                cx.background_executor().timer(PICK_UP).await;
                if this.update(cx, |this, cx| this.set(Step::Reading, cx)).is_err() {
                    break;
                }
                cx.background_executor().timer(READ).await;
                if this.update(cx, |this, cx| this.set(Step::Answering, cx)).is_err() {
                    break;
                }
                for _ in 0..words {
                    cx.background_executor().timer(WORD).await;
                    let shown = this.update(cx, |this, cx| {
                        this.words += 1;
                        cx.notify();
                    });
                    if shown.is_err() {
                        return;
                    }
                }
                cx.background_executor().timer(HOLD).await;
                let reset = this.update(cx, |this, cx| {
                    this.words = 0;
                    this.cycle += 1;
                    this.set(Step::Idle, cx);
                });
                if reset.is_err() {
                    break;
                }
            }));
        }

        let theme = cx.theme();
        let assistant = || Message::new().avatar(Avatar::new("AI").size(AvatarSize::Sm));
        let user = |id: ElementId, text: &'static str| {
            Message::new()
                .align(MessageAlign::End)
                .child(Bubble::new(id).align(BubbleAlign::End).child(text))
        };

        let history = HISTORY.into_iter().enumerate().map(|(ix, (from_user, text))| {
            if from_user {
                user(("history", ix).into(), text)
            } else {
                assistant().child(Bubble::new(("history", ix)).variant(BubbleVariant::Muted).child(text))
            }
        });

        let reading = self.step == Step::Reading;
        let step = TraceLine::new(
            "read",
            if reading {
                "Reading src/lexer.rs"
            } else {
                "Read src/lexer.rs"
            },
        )
        .icon(FILE_CODE)
        .status(if reading {
            TraceStatus::Running
        } else {
            TraceStatus::Done
        })
        .when(!reading, |this| this.description("212 lines"));
        let text = REPLY.split(' ').take(self.words).collect::<Vec<_>>().join(" ");

        div()
            .w(px(520.0))
            .h(px(380.0))
            .flex()
            .flex_col()
            .rounded(theme.radius + px(4.0))
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .overflow_hidden()
            .child(
                MessageScroller::new("chat")
                    .flex_1()
                    .min_h_0()
                    .jump_on_change(self.cycle)
                    .children(history)
                    .when(self.step != Step::Idle, |this| {
                        this.child(user("question".into(), QUESTION))
                    })
                    .when(matches!(self.step, Step::Reading | Step::Answering), |this| {
                        this.child(
                            assistant()
                                .child(Trace::new().child(step))
                                .when(!text.is_empty(), |this| {
                                    this.child(Bubble::new("reply").variant(BubbleVariant::Muted).child(text))
                                }),
                        )
                    }),
            )
    }
}
