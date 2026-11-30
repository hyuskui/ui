//! Chain of Thought
//!
//! The steps an agent took to reach an answer, behind a one-line summary. Steps arrive one at a
//! time as the agent works, with the sources it searched shown as chips.
//! @height 340

use std::time::Duration;

use gpui::{div, prelude::*, px, Animation, AnimationExt, Context, Task, Window};

use crate::icons::{icon, FILE_CODE, GLOBE, SEARCH, SPARKLES};
use crate::theme::ActiveTheme;
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::trace::{Trace, TraceCollapsible, TraceLine, TraceStatus};

/// The pause before the first step, how long each step runs, and how long the result stays up.
const START: Duration = Duration::from_millis(700);
const STEP: Duration = Duration::from_millis(1300);
const HOLD: Duration = Duration::from_millis(4000);
const FADE: Duration = Duration::from_millis(300);

struct Step {
    icon: &'static [u8],
    title: &'static str,
    /// Sources the step looked at, shown as chips under it.
    sources: &'static [&'static str],
}

const STEPS: [Step; 4] = [
    Step {
        icon: SEARCH,
        title: "Searching for GPUI animation APIs",
        sources: &["zed.dev", "docs.rs", "github.com"],
    },
    Step {
        icon: FILE_CODE,
        title: "Reading gpui/src/elements/animation.rs",
        sources: &[],
    },
    Step {
        icon: GLOBE,
        title: "Comparing easing curves",
        sources: &["easings.net", "cubic-bezier.com"],
    },
    Step {
        icon: SPARKLES,
        title: "Writing the answer",
        sources: &[],
    },
];

/// A chain of steps that plays out, settles into a summary, and starts over.
#[derive(Default)]
pub struct ChainOfThoughtPattern {
    /// How many steps have started; the last one is running until `done`.
    shown: usize,
    done: bool,
    /// The reader's choice; `None` keeps the chain open.
    open: Option<bool>,
    ticker: Option<Task<()>>,
}

impl Render for ChainOfThoughtPattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.ticker.is_none() {
            self.ticker = Some(cx.spawn(async move |this, cx| 'run: loop {
                cx.background_executor().timer(START).await;
                for shown in 1..=STEPS.len() {
                    if this.update(cx, |this, cx| { this.shown = shown; cx.notify(); }).is_err() {
                        break 'run;
                    }
                    cx.background_executor().timer(STEP).await;
                }
                if this.update(cx, |this, cx| { this.done = true; cx.notify(); }).is_err() {
                    break;
                }
                cx.background_executor().timer(HOLD).await;
                let reset = this.update(cx, |this, cx| {
                    this.shown = 0;
                    this.done = false;
                    this.open = None;
                    cx.notify();
                });
                if reset.is_err() {
                    break;
                }
            }));
        }

        let theme = cx.theme();
        let line = if self.done {
            TraceLine::new("summary", "Thought through 4 steps").icon(SPARKLES)
        } else {
            TraceLine::new("summary", "Thinking it through…")
                .icon(SPARKLES)
                .status(TraceStatus::Running)
        };
        let open = self.open.unwrap_or(true);

        let steps = STEPS.iter().take(self.shown).enumerate().map(|(ix, step)| {
            let running = !self.done && ix + 1 == self.shown;
            let status = if running { TraceStatus::Running } else { TraceStatus::Done };
            let chips = step.sources.iter().map(|source| {
                Badge::new(*source)
                    .variant(BadgeVariant::Secondary)
                    .font_weight(gpui::FontWeight::NORMAL)
                    .leading(icon(GLOBE).size(px(12.0)).text_color(theme.secondary_foreground))
            });
            div()
                .id(("step", ix))
                .flex()
                .flex_col()
                .gap_2()
                .child(TraceLine::new(("line", ix), step.title).icon(step.icon).status(status))
                .when(!step.sources.is_empty(), |this| {
                    this.child(div().flex().flex_wrap().gap_1p5().pl_6().children(chips))
                })
                // Each step fades in as it starts rather than popping into place.
                .with_animation(("enter", ix), Animation::new(FADE), |this, t| this.opacity(t))
        });

        div().w(px(480.0)).h(px(300.0)).child(
            Trace::new().child(
                TraceCollapsible::new("chain", open, line)
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.open = Some(*open);
                        cx.notify();
                    }))
                    .child(div().flex().flex_col().gap_3().py_1().children(steps)),
            ),
        )
    }
}
