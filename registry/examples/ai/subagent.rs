//! Subagent
//!
//! A subagent's run folded into one card: its name and task, a live status, the tool calls it
//! makes as they happen, and the summary it hands back to the main agent.
//! @height 450

use std::f32::consts::FRAC_PI_2;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, Context, FontWeight, Hsla, Task, Transformation, Window, div, prelude::*,
    pulsating_between, px, radians, relative, rgb,
};

use crate::icons::{BOT, CHEVRON_RIGHT, CIRCLE_CHECK, FILE_TEXT, FOLDER, SEARCH, icon};
use crate::theme::ActiveTheme;
use crate::ui::collapsible::Collapsible;
use crate::ui::spinner::{Spinner, SpinnerSize};
use crate::ui::trace::{Trace, TraceLine, TraceStatus};

/// The run advances in ticks: each tool call takes `CALL_TICKS`, then the result streams in at
/// `RESULT_CHARS` per tick. The finished card stays up for `HOLD_TICKS`.
const TICK: Duration = Duration::from_millis(100);
const CALL_TICKS: usize = 7;
const RESULT_CHARS: usize = 14;
const HOLD_TICKS: usize = 45;
/// Simulated seconds per tick, so the duration reads like a real run.
const SECONDS_PER_TICK: f32 = 0.3;

/// (icon, while running, once done, detail)
const CALLS: [(&[u8], &str, &str, &str); 6] = [
    (
        SEARCH,
        "Searching for fn .*auth",
        "Searched for fn .*auth",
        "14 matches",
    ),
    (
        FILE_TEXT,
        "Reading src/auth/mod.rs",
        "Read src/auth/mod.rs",
        "120 lines",
    ),
    (
        FILE_TEXT,
        "Reading src/auth/middleware.rs",
        "Read src/auth/middleware.rs",
        "64 lines",
    ),
    (
        SEARCH,
        "Searching for require_user",
        "Searched for require_user",
        "6 matches",
    ),
    (FOLDER, "Listing src/routes", "Listed src/routes", "9 files"),
    (
        FILE_TEXT,
        "Reading src/routes/auth.rs",
        "Read src/routes/auth.rs",
        "88 lines",
    ),
];

const RESULT: &str = "Auth lives in three places. The require_user middleware in src/auth/middleware.rs \
guards every /api route; Session::from_cookie in src/auth/session.rs validates the cookie; and the \
login, logout and refresh handlers are in src/routes/auth.rs.";

const RESULT_AT: usize = CALLS.len() * CALL_TICKS;
const DONE_AT: usize = RESULT_AT + RESULT.len().div_ceil(RESULT_CHARS);

/// An Explore subagent that searches, reads and reports, then runs again.
#[derive(Default)]
pub struct SubagentPattern {
    ticks: usize,
    /// The reader's choice; `None` keeps the card open.
    open: Option<bool>,
    ticker: Option<Task<()>>,
}

impl Render for SubagentPattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.ticker.is_none() {
            self.ticker = Some(cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(TICK).await;
                    let advanced = this.update(cx, |this, cx| {
                        this.ticks += 1;
                        if this.ticks > DONE_AT + HOLD_TICKS {
                            this.ticks = 0;
                            this.open = None;
                        }
                        // Nothing on screen changes during the hold, so it skips the renders.
                        if this.ticks <= DONE_AT {
                            cx.notify();
                        }
                    });
                    if advanced.is_err() {
                        break;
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
        let muted = theme.muted_foreground;
        let ticks = self.ticks.min(DONE_AT);
        let done = ticks == DONE_AT;
        let open = self.open.unwrap_or(true);
        let calls_made = ticks.div_ceil(CALL_TICKS).min(CALLS.len());
        let seconds = ticks as f32 * SECONDS_PER_TICK;

        let status = if done {
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .child(icon(CIRCLE_CHECK).size(px(14.0)).text_color(green))
                .child(format!("{seconds:.1}s · {} tool calls", CALLS.len()))
                .into_any_element()
        } else {
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .child(Spinner::new().size(SpinnerSize::Sm).color(muted))
                .child(
                    div().child(format!("Running · {seconds:.1}s")).with_animation(
                        "shimmer",
                        Animation::new(Duration::from_millis(1500))
                            .repeat()
                            .with_easing(pulsating_between(0.4, 1.0)),
                        |this, opacity| this.opacity(opacity),
                    ),
                )
                .into_any_element()
        };

        let header = div()
            .flex()
            .items_center()
            .gap_2()
            .h(px(48.0))
            .px_3()
            .hover(|style| style.bg(theme.accent.opacity(0.5)))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(28.0))
                    .rounded_md()
                    .bg(theme.muted)
                    .child(icon(BOT).text_color(theme.foreground)),
            )
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .gap_1p5()
                    .min_w_0()
                    .text_sm()
                    .child(
                        div()
                            .flex_none()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme.foreground)
                            .child("Explore"),
                    )
                    .child(div().min_w_0().truncate().text_color(muted).child("find auth handlers")),
            )
            .child(div().flex_1())
            .child(div().flex_none().text_xs().text_color(muted).child(status))
            .child(icon(CHEVRON_RIGHT).size(px(14.0)).text_color(muted).when(open, |this| {
                this.with_transformation(Transformation::rotate(radians(FRAC_PI_2)))
            }));

        let lines = CALLS[..calls_made]
            .iter()
            .enumerate()
            .map(|(ix, (svg, running, finished, detail))| {
                let running_now = ticks < (ix + 1) * CALL_TICKS;
                if running_now {
                    TraceLine::new(("call", ix), *running)
                        .icon(*svg)
                        .status(TraceStatus::Running)
                } else {
                    TraceLine::new(("call", ix), *finished).icon(*svg).description(*detail)
                }
            });

        let streamed = ticks.saturating_sub(RESULT_AT) * RESULT_CHARS;
        let result = (ticks > RESULT_AT).then(|| {
            div()
                .flex()
                .flex_col()
                .gap_1p5()
                .pt_3()
                .border_t_1()
                .border_color(theme.border)
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(muted)
                        .child("Result"),
                )
                .child(
                    div()
                        .text_sm()
                        .line_height(relative(1.6))
                        .text_color(theme.foreground)
                        // Cut on a char boundary, so non-ASCII text can stream too.
                        .child(match RESULT.char_indices().nth(streamed) {
                            Some((end, _)) => &RESULT[..end],
                            None => RESULT,
                        }),
                )
        });

        let body = div()
            .flex()
            .flex_col()
            .gap_3()
            .p_3()
            .pt_2()
            .child(Trace::new().children(lines))
            .children(result);

        div().w(px(520.0)).h(px(400.0)).child(
            div()
                .rounded_lg()
                .border_1()
                .border_color(theme.border)
                .bg(theme.card)
                .overflow_hidden()
                .child(
                    Collapsible::new("subagent", open)
                        .trigger(header)
                        .content(body)
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.open = Some(*open);
                            cx.notify();
                        })),
                ),
        )
    }
}
