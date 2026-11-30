//! Test Results
//!
//! A test run as the agent sees it: pass, fail and skip counts over a segmented bar, suites that
//! fold away once they pass, and the failing assertion opened with what was expected and received.
//! @height 480

use std::f32::consts::FRAC_PI_2;
use std::time::Duration;

use gpui::{
    AnyElement, Context, FontWeight, Hsla, Task, Transformation, Window, div, prelude::*, px, radians, relative, rgb,
};

use crate::icons::{CHEVRON_RIGHT, CIRCLE_CHECK, CIRCLE_MINUS, CIRCLE_X, icon};
use crate::theme::ActiveTheme;
use crate::ui::badge::Badge;
use crate::ui::collapsible::Collapsible;
use crate::ui::scroll_area::ScrollArea;
use crate::ui::spinner::{Spinner, SpinnerSize};

const MONO: &str = "Geist Mono";
/// How often a test finishes, and how long the finished run stays up.
const TICK: Duration = Duration::from_millis(260);
const HOLD: Duration = Duration::from_millis(4000);

#[derive(Clone, Copy, PartialEq)]
enum Outcome {
    Pass,
    Fail,
    Skip,
}

struct Test {
    name: &'static str,
    ms: u32,
    outcome: Outcome,
}

struct Suite {
    file: &'static str,
    tests: &'static [Test],
}

const fn test(name: &'static str, ms: u32, outcome: Outcome) -> Test {
    Test { name, ms, outcome }
}

const SUITES: [Suite; 3] = [
    Suite {
        file: "auth/session.test.ts",
        tests: &[
            test("creates a session on login", 18, Outcome::Pass),
            test("rejects an expired token", 9, Outcome::Pass),
            test("refreshes a session near expiry", 22, Outcome::Pass),
            test("clears the cookie on logout", 6, Outcome::Pass),
        ],
    },
    Suite {
        file: "api/projects.test.ts",
        tests: &[
            test("lists the user's projects", 41, Outcome::Pass),
            test("creates a project", 37, Outcome::Pass),
            test("returns 404 for a missing project", 12, Outcome::Fail),
            test("rejects a duplicate name", 15, Outcome::Pass),
            test("paginates with a cursor", 28, Outcome::Pass),
        ],
    },
    Suite {
        file: "utils/format.test.ts",
        tests: &[
            test("formats relative dates", 3, Outcome::Pass),
            test("pluralizes counts", 2, Outcome::Pass),
            test("formats currency in the user's locale", 0, Outcome::Skip),
        ],
    },
];

/// Where a test is in the run.
#[derive(Clone, Copy, PartialEq)]
enum State {
    Pending,
    Running,
    Finished(Outcome),
}

fn total() -> usize {
    SUITES.iter().map(|suite| suite.tests.len()).sum()
}

/// A run of three suites with one failure, ticking in test by test, then starting over.
#[derive(Default)]
pub struct TestResultsPattern {
    /// How many tests have finished, in order across the suites.
    finished: usize,
    /// The reader's choice per suite; `None` follows the run.
    open: [Option<bool>; 3],
    ticker: Option<Task<()>>,
}

impl Render for TestResultsPattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.ticker.is_none() {
            self.ticker = Some(cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(TICK).await;
                    let Ok(done) = this.update(cx, |this, cx| {
                        this.finished += 1;
                        cx.notify();
                        this.finished == total()
                    }) else {
                        break;
                    };
                    if done {
                        cx.background_executor().timer(HOLD).await;
                        let restarted = this.update(cx, |this, cx| {
                            this.finished = 0;
                            this.open = [None; 3];
                            cx.notify();
                        });
                        if restarted.is_err() {
                            break;
                        }
                    }
                }
            }));
        }

        let theme = cx.theme();
        // The theme has no success color, so pick a green that reads on its background.
        let green: Hsla = if theme.background.l > 0.5 {
            rgb(0x16a34a)
        } else {
            rgb(0x4ade80)
        }
        .into();
        let red = theme.destructive;
        let muted = theme.muted_foreground;

        let state_of = |index: usize, outcome: Outcome| {
            if index < self.finished {
                State::Finished(outcome)
            } else if index == self.finished {
                State::Running
            } else {
                State::Pending
            }
        };
        let status_icon = |state: State| -> AnyElement {
            match state {
                State::Finished(Outcome::Pass) => {
                    icon(CIRCLE_CHECK).size(px(14.0)).text_color(green).into_any_element()
                }
                State::Finished(Outcome::Fail) => icon(CIRCLE_X).size(px(14.0)).text_color(red).into_any_element(),
                State::Finished(Outcome::Skip) => {
                    icon(CIRCLE_MINUS).size(px(14.0)).text_color(muted).into_any_element()
                }
                State::Running => Spinner::new().size(SpinnerSize::Sm).color(muted).into_any_element(),
                State::Pending => div()
                    .flex_none()
                    .size(px(12.0))
                    .mx(px(1.0))
                    .rounded_full()
                    .border_1()
                    .border_color(muted.opacity(0.4))
                    .into_any_element(),
            }
        };

        // Counts and time so far.
        let (mut passed, mut failed, mut skipped, mut ms) = (0, 0, 0, 0);
        for test in SUITES.iter().flat_map(|suite| suite.tests).take(self.finished) {
            ms += test.ms;
            match test.outcome {
                Outcome::Pass => passed += 1,
                Outcome::Fail => failed += 1,
                Outcome::Skip => skipped += 1,
            }
        }
        let total = total();
        let running = self.finished < total;
        let share = |count: usize| relative(count as f32 / total as f32);

        let badge = |label: String, color: Hsla| Badge::new(label).bg(color.opacity(0.12)).text_color(color);
        let summary = div()
            .flex()
            .flex_col()
            .gap_3()
            .p_3()
            .border_b_1()
            .border_color(theme.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .child(badge(format!("{passed} passed"), green))
                    .child(badge(format!("{failed} failed"), red))
                    .child(badge(format!("{skipped} skipped"), muted))
                    .child(div().flex_1())
                    .when(running, |this| {
                        this.child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child(format!("{} / {total}", self.finished)),
                        )
                    })
                    .child(
                        div()
                            .w(px(48.0))
                            .flex()
                            .justify_end()
                            .font_family(MONO)
                            .text_xs()
                            .text_color(theme.foreground)
                            .child(format!("{ms}ms")),
                    ),
            )
            .child(
                div()
                    .flex()
                    .w_full()
                    .h(px(6.0))
                    .rounded_full()
                    .overflow_hidden()
                    .bg(theme.muted)
                    .child(div().h_full().w(share(passed)).bg(green))
                    .child(div().h_full().w(share(failed)).bg(red))
                    .child(div().h_full().w(share(skipped)).bg(muted.opacity(0.5))),
            );

        let diff = || {
            div()
                .flex()
                .flex_col()
                .gap_0p5()
                .ml(px(30.0))
                .mr_2()
                .my_1()
                .p_2()
                .rounded_md()
                .border_1()
                .border_color(red.opacity(0.3))
                .bg(red.opacity(0.05))
                .font_family(MONO)
                .text_xs()
                .child(div().text_color(theme.foreground).child("expect(res.status).toBe(404)"))
                .child(div().mt_1().text_color(green).child("- Expected  404"))
                .child(div().text_color(red).child("+ Received  500"))
                .child(div().mt_1().text_color(muted).child("at api/projects.test.ts:48:31"))
        };

        let mut start = 0;
        let suites = SUITES.iter().enumerate().map(|(ix, suite)| {
            let first = start;
            start += suite.tests.len();
            let states: Vec<State> = suite
                .tests
                .iter()
                .enumerate()
                .map(|(i, test)| state_of(first + i, test.outcome))
                .collect();
            let done = states.iter().filter(|s| matches!(s, State::Finished(_))).count();
            let has_failure = states.contains(&State::Finished(Outcome::Fail));
            let suite_state = if states.contains(&State::Running) {
                State::Running
            } else if done == states.len() {
                State::Finished(if has_failure { Outcome::Fail } else { Outcome::Pass })
            } else {
                State::Pending
            };
            // Follow the run: open while it runs, and stay open on a failure.
            let open = self.open[ix].unwrap_or(suite_state == State::Running || has_failure);

            let row = div()
                .id(("suite", ix))
                .flex()
                .items_center()
                .gap_2()
                .h(px(32.0))
                .px_2()
                .rounded_md()
                .hover(|style| style.bg(theme.accent))
                .child(icon(CHEVRON_RIGHT).size(px(14.0)).text_color(muted).when(open, |this| {
                    this.with_transformation(Transformation::rotate(radians(FRAC_PI_2)))
                }))
                .child(status_icon(suite_state))
                .child(
                    div()
                        .font_family(MONO)
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.foreground)
                        .when(suite_state == State::Pending, |this| this.text_color(muted))
                        .child(suite.file),
                )
                .child(div().flex_1())
                .child(
                    div()
                        .font_family(MONO)
                        .text_xs()
                        .text_color(muted)
                        .child(format!("{done}/{}", suite.tests.len())),
                );

            let tests = suite.tests.iter().zip(states).enumerate().map(|(i, (test, state))| {
                let timing = match state {
                    State::Finished(Outcome::Skip) => "skipped".to_string(),
                    State::Finished(_) => format!("{}ms", test.ms),
                    _ => String::new(),
                };
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .id(("test", first + i))
                            .flex()
                            .items_center()
                            .gap_2()
                            .h(px(26.0))
                            .pl(px(30.0))
                            .pr_2()
                            .rounded_md()
                            .hover(|style| style.bg(theme.accent))
                            .child(status_icon(state))
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .text_xs()
                                    .text_color(match state {
                                        State::Finished(Outcome::Fail) => red,
                                        State::Finished(Outcome::Pass) | State::Running => theme.foreground,
                                        _ => muted,
                                    })
                                    .child(test.name),
                            )
                            .child(div().flex_1())
                            .child(div().font_family(MONO).text_xs().text_color(muted).child(timing)),
                    )
                    .when(state == State::Finished(Outcome::Fail), |this| this.child(diff()))
            });

            Collapsible::new(("suite-panel", ix), open)
                .trigger(row)
                .content(div().flex().flex_col().pb_1().children(tests))
                .on_open_change(cx.listener(move |this, open: &bool, _, cx| {
                    this.open[ix] = Some(*open);
                    cx.notify();
                }))
        });
        let suites: Vec<_> = suites.collect();

        div()
            .w(px(520.0))
            .h(px(440.0))
            .flex()
            .flex_col()
            .rounded_lg()
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .overflow_hidden()
            .child(summary)
            .child(
                ScrollArea::new("suites")
                    .flex_1()
                    .min_h_0()
                    .child(div().flex().flex_col().p_1p5().children(suites)),
            )
    }
}
