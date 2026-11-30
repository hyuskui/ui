//! Task
//!
//! The steps an agent takes, as it takes them. Each read or search lands under a collapsible
//! header, with the files it touched as chips.
//! @height 320

use std::time::Duration;

use gpui::{div, prelude::*, px, Animation, AnimationExt, Context, Task, Window};

use crate::icons::{icon, FILE_CODE, SEARCH};
use crate::theme::ActiveTheme;
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::trace::{Trace, TraceCollapsible, TraceLine, TraceStatus};

/// How long each item takes to arrive, and how long the finished task stays up.
const STEP: Duration = Duration::from_millis(900);
const HOLD: Duration = Duration::from_millis(4000);
const FADE: Duration = Duration::from_millis(250);

/// What the agent did and the file it did it to, if any.
const ITEMS: [(&str, Option<&str>); 5] = [
    ("Searching \"theme\" across registry/", None),
    ("Read", Some("theme.rs")),
    ("Read", Some("ui/button.rs")),
    ("Found 12 matches in", Some("examples/")),
    ("Read", Some("icons.rs")),
];

/// A task that collects its items one by one, finishes, and starts over.
#[derive(Default)]
pub struct TaskPattern {
    shown: usize,
    /// The reader's choice; `None` keeps the task open.
    open: Option<bool>,
    ticker: Option<Task<()>>,
}

impl Render for TaskPattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.ticker.is_none() {
            self.ticker = Some(cx.spawn(async move |this, cx| 'run: loop {
                for shown in 1..=ITEMS.len() {
                    cx.background_executor().timer(STEP).await;
                    if this.update(cx, |this, cx| { this.shown = shown; cx.notify(); }).is_err() {
                        break 'run;
                    }
                }
                cx.background_executor().timer(HOLD).await;
                let reset = this.update(cx, |this, cx| {
                    this.shown = 0;
                    this.open = None;
                    cx.notify();
                });
                if reset.is_err() {
                    break;
                }
            }));
        }

        let theme = cx.theme();
        let done = self.shown == ITEMS.len();
        let line = if done {
            TraceLine::new("task", "Found project files")
                .icon(SEARCH)
                .description(format!("{} files", ITEMS.iter().filter(|(_, file)| file.is_some()).count()))
        } else {
            TraceLine::new("task", "Searching project files")
                .icon(SEARCH)
                .status(TraceStatus::Running)
        };
        let open = self.open.unwrap_or(true);

        let items = ITEMS.iter().take(self.shown).enumerate().map(|(ix, (action, file))| {
            div()
                .id(("item", ix))
                .flex()
                .items_center()
                .gap_2()
                .h(px(24.0))
                .child(*action)
                .children(file.map(|file| {
                    Badge::new(file)
                        .variant(BadgeVariant::Outline)
                        .font_weight(gpui::FontWeight::NORMAL)
                        .font_family("Geist Mono")
                        .leading(icon(FILE_CODE).size(px(12.0)).text_color(theme.muted_foreground))
                }))
                // Items slide up a few pixels as they fade in, like a log line arriving.
                .with_animation(("enter", ix), Animation::new(FADE), |this, t| {
                    this.opacity(t).mt(px(4.0 * (1.0 - t)))
                })
        });

        div().w(px(460.0)).h(px(280.0)).child(
            Trace::new().child(
                TraceCollapsible::new("task", open, line)
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.open = Some(*open);
                        cx.notify();
                    }))
                    .child(div().flex().flex_col().gap_1().children(items)),
            ),
        )
    }
}
