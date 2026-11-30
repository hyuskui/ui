//! Plan
//!
//! The steps an agent intends to take and how far it has got. Each item goes from pending to in
//! progress to done, and the bar and count follow.
//! @height 400

use std::time::Duration;

use gpui::{
    div, prelude::*, pulsating_between, px, Animation, AnimationExt, Context, FontWeight, Task,
    Window,
};

use crate::icons::{icon, CIRCLE_CHECK};
use crate::theme::ActiveTheme;
use crate::ui::card::{Card, CardSize};
use crate::ui::progress::Progress;
use crate::ui::spinner::{Spinner, SpinnerSize};

/// How long each step takes, the pause before the first, and how long the finished plan stays up.
const STEP: Duration = Duration::from_millis(1500);
const START: Duration = Duration::from_millis(800);
const HOLD: Duration = Duration::from_millis(4000);
const SHIMMER: Duration = Duration::from_millis(1500);

const ITEMS: [&str; 5] = [
    "Add a theme toggle to the header",
    "Store the choice in local storage",
    "Swap the color tokens at runtime",
    "Match the code block colors",
    "Test both themes in the previews",
];

/// A plan that works through its steps and starts over.
#[derive(Default)]
pub struct PlanPattern {
    /// Steps finished. The step at this index is in progress once `started`.
    done: usize,
    started: bool,
    ticker: Option<Task<()>>,
}

impl Render for PlanPattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.ticker.is_none() {
            self.ticker = Some(cx.spawn(async move |this, cx| 'run: loop {
                cx.background_executor().timer(START).await;
                if this.update(cx, |this, cx| { this.started = true; cx.notify(); }).is_err() {
                    break;
                }
                for done in 1..=ITEMS.len() {
                    cx.background_executor().timer(STEP).await;
                    if this.update(cx, |this, cx| { this.done = done; cx.notify(); }).is_err() {
                        break 'run;
                    }
                }
                cx.background_executor().timer(HOLD).await;
                let reset = this.update(cx, |this, cx| {
                    this.done = 0;
                    this.started = false;
                    cx.notify();
                });
                if reset.is_err() {
                    break;
                }
            }));
        }

        let theme = cx.theme();
        let total = ITEMS.len();
        let percent = self.done as f32 / total as f32 * 100.0;

        let items = ITEMS.iter().enumerate().map(|(ix, item)| {
            let done = ix < self.done;
            let running = self.started && ix == self.done;
            let marker = if done {
                icon(CIRCLE_CHECK).text_color(theme.primary).into_any_element()
            } else if running {
                Spinner::new()
                    .size(SpinnerSize::Md)
                    .color(theme.foreground)
                    .into_any_element()
            } else {
                // Lucide's empty circle: a 2px ring inset 2px in the 16px box.
                div()
                    .size(px(16.0))
                    .p(px(2.0))
                    .child(div().size_full().rounded_full().border_2().border_color(theme.border))
                    .into_any_element()
            };
            let label = div().id(("label", ix)).min_w_0().truncate().child(*item);
            let label = if running {
                label
                    .text_color(theme.foreground)
                    .with_animation(
                        ("shimmer", ix),
                        Animation::new(SHIMMER).repeat().with_easing(pulsating_between(0.4, 1.0)),
                        |this, opacity| this.opacity(opacity),
                    )
                    .into_any_element()
            } else if done {
                label.text_color(theme.muted_foreground).line_through().into_any_element()
            } else {
                label.text_color(theme.muted_foreground).into_any_element()
            };
            div()
                .flex()
                .items_center()
                .gap_3()
                .h(px(28.0))
                .text_sm()
                .child(div().flex_none().size(px(16.0)).child(marker))
                .child(label)
        });

        let status = if self.done == total {
            "Done".to_string()
        } else if self.started {
            format!("Step {} of {total}", self.done + 1)
        } else {
            "Starting…".to_string()
        };

        div().w(px(440.0)).h(px(360.0)).child(
            Card::new()
                .size(CardSize::Sm)
                .title("Add dark mode to the docs")
                .description("5 steps, planned from your request")
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child(status)
                                        .child(
                                            div()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(theme.foreground)
                                                .child(format!("{} of {total}", self.done)),
                                        ),
                                )
                                .child(Progress::new(percent).id("plan-progress")),
                        )
                        .child(div().flex().flex_col().gap_1().children(items)),
                ),
        )
    }
}
