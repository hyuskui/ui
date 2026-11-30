//! Tool
//!
//! A tool call from input to output. The line shimmers while the tool runs, then expands to show
//! the arguments the agent sent and what came back.
//! @height 420

use std::time::Duration;

use gpui::{div, prelude::*, px, Context, Task, Window};

use crate::icons::{GLOBE, SEARCH};
use crate::theme::ActiveTheme;
use crate::ui::code_block::{CodeBlock, Language};
use crate::ui::trace::{Trace, TraceCollapsible, TraceLine, TraceStatus};

/// How long the call runs before its output arrives, and how long the result stays up.
const RUN: Duration = Duration::from_millis(1800);
const HOLD: Duration = Duration::from_millis(4200);

const INPUT: &str = r#"{
  "query": "gpui with_animation easing",
  "max_results": 3
}"#;

const RESULTS: [(&str, &str); 3] = [
    ("Animation in GPUI", "zed.dev/blog/gpui-animation"),
    ("gpui::Animation", "docs.rs/gpui/latest/gpui/struct.Animation"),
    ("Easing functions cheat sheet", "easings.net"),
];

/// A web search call that runs, finishes, and starts over.
#[derive(Default)]
pub struct ToolPattern {
    done: bool,
    /// The reader's choice; `None` follows the call, open once its output is in.
    open: Option<bool>,
    ticker: Option<Task<()>>,
}

impl Render for ToolPattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.ticker.is_none() {
            self.ticker = Some(cx.spawn(async move |this, cx| loop {
                cx.background_executor().timer(RUN).await;
                if this.update(cx, |this, cx| { this.done = true; cx.notify(); }).is_err() {
                    break;
                }
                cx.background_executor().timer(HOLD).await;
                if this
                    .update(cx, |this, cx| { this.done = false; this.open = None; cx.notify(); })
                    .is_err()
                {
                    break;
                }
            }));
        }

        let theme = cx.theme();
        let (title, status) = if self.done {
            ("Searched the web", TraceStatus::Done)
        } else {
            ("Searching the web", TraceStatus::Running)
        };
        let line = TraceLine::new("call", title)
            .icon(SEARCH)
            .status(status)
            .when(self.done, |this| this.description("3 results"));
        let open = self.open.unwrap_or(self.done);

        let label = |text: &'static str| {
            div()
                .text_xs()
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(theme.muted_foreground)
                .child(text)
        };
        let results = RESULTS.iter().enumerate().map(|(ix, (title, url))| {
            div()
                .id(("result", ix))
                .flex()
                .items_center()
                .gap_2()
                .min_w_0()
                .child(
                    svg_icon(GLOBE).text_color(theme.muted_foreground),
                )
                .child(div().text_color(theme.foreground).truncate().child(*title))
                .child(div().flex_none().text_xs().text_color(theme.muted_foreground).child(*url))
        });

        div().w(px(480.0)).h(px(360.0)).child(
            Trace::new().child(
                TraceCollapsible::new("tool", open, line)
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.open = Some(*open);
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(label("Input"))
                            .child(
                                CodeBlock::new("input", INPUT)
                                    .language(Language::Json)
                                    .copy_button(false),
                            )
                            .child(label("Output"))
                            .child(div().flex().flex_col().gap_1p5().children(results)),
                    ),
            ),
        )
    }
}

fn svg_icon(data: &'static [u8]) -> gpui::Svg {
    crate::icons::icon(data).size(px(14.0))
}
