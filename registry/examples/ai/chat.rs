//! Chat
//!
//! A conversation with an agent. The reader asks, the agent shows the step it takes, then its reply
//! streams in while the thread stays pinned to the newest line.
//! @height 420

use std::{sync::Arc, time::Duration};

use gpui::{div, prelude::*, px, Animation, AnimationExt, Context, ElementId, Task, Window};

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

/// shadcn's "slide-up" message animation: a sent message rises 10px into place as it fades in,
/// over 260ms on `cubic-bezier(0.16, 1, 0.3, 1)`.
const SLIDE_UP: Duration = Duration::from_millis(260);
const SLIDE_UP_RISE: f32 = 10.0;

/// A CSS cubic-bézier timing function: solves x for `t` by Newton's method and returns y.
fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32) -> impl Fn(f32) -> f32 {
    move |t| {
        let at = |a: f32, b: f32, s: f32| 3.0 * a * s * (1.0 - s).powi(2) + 3.0 * b * s * s * (1.0 - s) + s.powi(3);
        let slope = |a: f32, b: f32, s: f32| 3.0 * a * (1.0 - s).powi(2) + 6.0 * (b - a) * s * (1.0 - s) + 3.0 * (1.0 - b) * s * s;
        let mut s = t.clamp(0.0, 1.0);
        for _ in 0..8 {
            let dx = slope(x1, x2, s);
            if dx.abs() < 1e-6 {
                break;
            }
            s = (s - (at(x1, x2, s) - t) / dx).clamp(0.0, 1.0);
        }
        at(y1, y2, s)
    }
}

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
        // The reader's messages slide up as they are sent; the agent's replies stream in instead.
        let user = |id: ElementId, text: &'static str| {
            let enter = ElementId::NamedChild(Arc::new(id.clone()), "enter".into());
            div()
                .relative()
                .child(
                    Message::new()
                        .align(MessageAlign::End)
                        .child(Bubble::new(id).align(BubbleAlign::End).variant(BubbleVariant::Muted).child(text)),
                )
                .with_animation(enter, Animation::new(SLIDE_UP).with_easing(cubic_bezier(0.16, 1.0, 0.3, 1.0)), |this, t| {
                    this.opacity(t).top(px(SLIDE_UP_RISE * (1.0 - t)))
                })
        };

        let history = HISTORY.into_iter().enumerate().map(|(ix, (from_user, text))| {
            if from_user {
                user(("history", ix).into(), text).into_any_element()
            } else {
                assistant().child(Bubble::new(("history", ix)).variant(BubbleVariant::Muted).child(text)).into_any_element()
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
