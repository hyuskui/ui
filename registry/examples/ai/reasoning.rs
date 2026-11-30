//! Reasoning
//!
//! The agent's thinking as it streams in. The trigger shimmers while the model thinks, then
//! collapses to how long it took; click it to read the thoughts again.
//! @height 280

use std::time::Duration;

use gpui::{div, prelude::*, px, Context, Task, Window};

use crate::icons::SPARKLES;
use crate::theme::ActiveTheme;
use crate::ui::trace::{Trace, TraceCollapsible, TraceLine, TraceStatus};

/// One streamed word, the beat before the block collapses, and how long the summary stays up.
const WORD: Duration = Duration::from_millis(55);
const SETTLE: Duration = Duration::from_millis(700);
const HOLD: Duration = Duration::from_millis(4000);

const THOUGHT: &str = "The user wants the sidebar to remember whether it was collapsed. \
    The state lives in the view today, so it resets on every reload. Persisting it to local \
    storage is the smallest change: read it once when the view is built, write it in the \
    toggle handler. I should debounce the write so dragging the resize handle doesn't hit \
    storage on every frame, and fall back to expanded when nothing is saved yet.";

/// A thought that streams in, collapses to its duration, and starts over.
#[derive(Default)]
pub struct ReasoningPattern {
    /// How many words of `THOUGHT` have arrived.
    words: usize,
    done: bool,
    /// The reader's choice; `None` follows the stream: open while thinking, closed after.
    open: Option<bool>,
    ticker: Option<Task<()>>,
}

impl Render for ReasoningPattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.ticker.is_none() {
            self.ticker = Some(cx.spawn(async move |this, cx| {
                let total = THOUGHT.split_whitespace().count();
                'run: loop {
                    for words in 1..=total {
                        cx.background_executor().timer(WORD).await;
                        if this.update(cx, |this, cx| { this.words = words; cx.notify(); }).is_err() {
                            break 'run;
                        }
                    }
                    cx.background_executor().timer(SETTLE).await;
                    if this.update(cx, |this, cx| { this.done = true; cx.notify(); }).is_err() {
                        break;
                    }
                    cx.background_executor().timer(HOLD).await;
                    let reset = this.update(cx, |this, cx| {
                        *this = Self { ticker: this.ticker.take(), ..Self::default() };
                        cx.notify();
                    });
                    if reset.is_err() {
                        break;
                    }
                }
            }));
        }

        let theme = cx.theme();
        // Measured from the stream itself, so the summary matches what the reader just watched.
        let seconds = (WORD * THOUGHT.split_whitespace().count() as u32).as_secs_f32().round();
        let line = if self.done {
            TraceLine::new("reasoning", format!("Thought for {seconds}s")).icon(SPARKLES)
        } else {
            TraceLine::new("reasoning", "Thinking…")
                .icon(SPARKLES)
                .status(TraceStatus::Running)
        };
        let open = self.open.unwrap_or(!self.done);
        let text = THOUGHT
            .split_whitespace()
            .take(self.words)
            .collect::<Vec<_>>()
            .join(" ");

        div().w(px(480.0)).h(px(240.0)).child(
            Trace::new().child(
                TraceCollapsible::new("thought", open, line)
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.open = Some(*open);
                        cx.notify();
                    }))
                    .child(
                        div()
                            .min_h(px(22.0))
                            .text_color(theme.muted_foreground)
                            .child(text),
                    ),
            ),
        )
    }
}
