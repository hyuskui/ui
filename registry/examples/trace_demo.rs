use std::time::Duration;

use gpui::{div, prelude::*, px, Context, Task, Window};

use crate::ui::trace::{Trace, TraceCollapsible, TraceLine, TraceStatus};
use crate::icons::{ARROW_UP_RIGHT, FILE, GLOBE, PENCIL, SEARCH, TERMINAL};

/// How long each simulated step runs.
const STEP: Duration = Duration::from_millis(1100);
const MONO: &str = "Geist Mono";

struct Step {
    icon: &'static [u8],
    title: &'static str,
    /// Shown while the step runs, when the outcome is part of the finished title.
    running_title: Option<&'static str>,
    description: Option<&'static str>,
    output: Option<&'static str>,
    failed: bool,
    link: bool,
}

const STEPS: [Step; 7] = [
    Step {
        icon: SEARCH,
        title: "Searched for minimumReleaseAge",
        running_title: None,
        description: Some("3 results"),
        output: None,
        failed: false,
        link: false,
    },
    Step {
        icon: GLOBE,
        title: "Read the pnpm settings docs",
        running_title: None,
        description: None,
        output: None,
        failed: false,
        link: true,
    },
    Step {
        icon: FILE,
        title: "Read pnpm-workspace.yaml",
        running_title: None,
        description: Some("42 lines"),
        output: None,
        failed: false,
        link: false,
    },
    Step {
        icon: PENCIL,
        title: "Edited pnpm-workspace.yaml",
        running_title: None,
        description: Some("+2 -1"),
        output: None,
        failed: false,
        link: false,
    },
    Step {
        icon: TERMINAL,
        title: "Ran pnpm test, 1 failed",
        running_title: Some("Running pnpm test"),
        description: Some("4.2s"),
        output: Some(
            "FAIL  registry/resolve.test.ts\nExpected minimumReleaseAge to be 1440, got \"1440\"",
        ),
        failed: true,
        link: false,
    },
    Step {
        icon: PENCIL,
        title: "Edited pnpm-workspace.yaml",
        running_title: None,
        description: Some("+1 -1"),
        output: None,
        failed: false,
        link: false,
    },
    Step {
        icon: TERMINAL,
        title: "Ran pnpm test",
        running_title: None,
        description: Some("3.9s"),
        output: Some("Test Files  12 passed (12)\n     Tests  48 passed (48)"),
        failed: false,
        link: false,
    },
];

/// Plays an agent's run back one step at a time, the way a streamed trace arrives.
#[derive(Default)]
pub struct TraceDemo {
    /// Steps before this index are finished; this one is running.
    progress: usize,
    /// What the reader chose for each expandable row; `None` follows the step, open while
    /// it runs.
    open: [Option<bool>; STEPS.len()],
    ticker: Option<Task<()>>,
}

impl Render for TraceDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.ticker.is_none() {
            self.ticker = Some(cx.spawn(async move |this, cx| loop {
                cx.background_executor().timer(STEP).await;
                let finished = this
                    .update(cx, |this, cx| {
                        this.progress += 1;
                        cx.notify();
                        this.progress >= STEPS.len()
                    })
                    .unwrap_or(true);
                if finished {
                    break;
                }
            }));
        }

        let rows = STEPS.iter().enumerate().map(|(ix, step)| {
            let status = if ix < self.progress {
                if step.failed {
                    TraceStatus::Error
                } else {
                    TraceStatus::Done
                }
            } else if ix == self.progress {
                TraceStatus::Running
            } else {
                TraceStatus::Pending
            };
            let title = match (status, step.running_title) {
                (TraceStatus::Running | TraceStatus::Pending, Some(running)) => running,
                _ => step.title,
            };
            let line = TraceLine::new(("line", ix), title)
                .icon(step.icon)
                .status(status)
                .when_some(
                    step.description.filter(|_| status != TraceStatus::Pending),
                    |this, description| this.description(description),
                );

            match step.output {
                Some(output) => {
                    let open = self.open[ix].unwrap_or(status == TraceStatus::Running);
                    TraceCollapsible::new(("step", ix), open, line)
                        .on_open_change(cx.listener(move |this, open: &bool, _, cx| {
                            this.open[ix] = Some(*open);
                            cx.notify();
                        }))
                        .child(
                            div()
                                .font_family(MONO)
                                .text_xs()
                                .children(output.lines().map(|line| div().child(line))),
                        )
                        .into_any_element()
                }
                None if step.link => line
                    .indicator(ARROW_UP_RIGHT)
                    .on_click(|_, _, _| {})
                    .into_any_element(),
                None => line.into_any_element(),
            }
        });

        div()
            .w(px(440.0))
            .h(px(300.0))
            .child(Trace::new().children(rows))
    }
}
