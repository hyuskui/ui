//! Terminal
//!
//! A command's output as it streams in. The panel follows the newest line, and the header turns
//! from a spinner into a check with the run time once the command exits.
//! @height 380

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, ClickEvent, ClipboardItem, Context, FontWeight, Task, Window, div, prelude::*,
    pulsating_between, px, rgb,
};

use crate::icons::{CHECK, COPY, TERMINAL, icon};
use crate::ui::message_scroller::MessageScroller;
use crate::ui::spinner::{Spinner, SpinnerSize};
use crate::ui::tooltip::Tooltip;

const MONO: &str = "Geist Mono";
/// A terminal stays dark in both themes, like the one it stands for.
const BG: u32 = 0x09090b;
const HEADER: u32 = 0x18181b;
const BORDER: u32 = 0x27272a;
const TEXT: u32 = 0xfafafa;
const MUTED: u32 = 0xa1a1aa;
const GREEN: u32 = 0x4ade80;

/// How often a line arrives, and how long the finished output stays up.
const LINE: Duration = Duration::from_millis(170);
const HOLD: Duration = Duration::from_millis(4000);
const COPIED_FOR: Duration = Duration::from_secs(2);

const COMMAND: &str = "cargo build";
const OUTPUT: [(&str, &str); 18] = [
    ("Compiling", "proc-macro2 v1.0.92"),
    ("Compiling", "unicode-ident v1.0.14"),
    ("Compiling", "libc v0.2.169"),
    ("Compiling", "serde v1.0.217"),
    ("Compiling", "cfg-if v1.0.0"),
    ("Compiling", "smallvec v1.13.2"),
    ("Compiling", "quote v1.0.38"),
    ("Compiling", "syn v2.0.96"),
    ("Compiling", "parking_lot_core v0.9.10"),
    ("Compiling", "serde_derive v1.0.217"),
    ("Compiling", "tokio v1.43.0"),
    ("Compiling", "hyper v1.5.2"),
    ("Compiling", "axum-core v0.5.0"),
    ("Compiling", "axum v0.8.1"),
    ("Compiling", "sqlx v0.8.3"),
    ("Compiling", "app-core v0.1.0 (/work/app/crates/core)"),
    ("Compiling", "app-server v0.1.0 (/work/app/crates/server)"),
    ("Finished", "`dev` profile [unoptimized + debuginfo] target(s) in 4.21s"),
];

/// `cargo build` streaming its output, then starting over.
#[derive(Default)]
pub struct TerminalPattern {
    shown: usize,
    /// Bumped on every restart, so the output follows the bottom again.
    runs: usize,
    copied: bool,
    ticker: Option<Task<()>>,
    copy_reset: Option<Task<()>>,
}

impl TerminalPattern {
    fn copy(&mut self, cx: &mut Context<Self>) {
        let text = OUTPUT[..self.shown]
            .iter()
            .map(|(verb, rest)| format!("{verb:>12} {rest}"))
            .collect::<Vec<_>>()
            .join("\n");
        cx.write_to_clipboard(ClipboardItem::new_string(format!("$ {COMMAND}\n{text}")));
        self.copied = true;
        cx.notify();
        // Replacing the task cancels the reset from an earlier click.
        self.copy_reset = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(COPIED_FOR).await;
            this.update(cx, |this, cx| {
                this.copied = false;
                cx.notify();
            })
            .ok();
        }));
    }
}

impl Render for TerminalPattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.ticker.is_none() {
            self.ticker = Some(cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(LINE).await;
                    let Ok(finished) = this.update(cx, |this, cx| {
                        this.shown += 1;
                        cx.notify();
                        this.shown == OUTPUT.len()
                    }) else {
                        break;
                    };
                    if finished {
                        cx.background_executor().timer(HOLD).await;
                        let restarted = this.update(cx, |this, cx| {
                            this.shown = 0;
                            this.runs += 1;
                            cx.notify();
                        });
                        if restarted.is_err() {
                            break;
                        }
                    }
                }
            }));
        }

        let done = self.shown == OUTPUT.len();

        let status = if done {
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .text_color(rgb(GREEN))
                .child(icon(CHECK).size(px(14.0)).text_color(rgb(GREEN)))
                .child("4.21s")
        } else {
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .text_color(rgb(MUTED))
                .child(Spinner::new().size(SpinnerSize::Sm).color(rgb(MUTED).into()))
                .child("Running")
        };

        let copy = Tooltip::new("copy-tip", if self.copied { "Copied" } else { "Copy output" }).trigger(
            div()
                .id("copy")
                .flex()
                .items_center()
                .justify_center()
                .size(px(24.0))
                .rounded_md()
                .cursor_pointer()
                .hover(|style| style.bg(rgb(BORDER)))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.copy(cx)))
                .child(
                    icon(if self.copied { CHECK } else { COPY })
                        .size(px(14.0))
                        .text_color(rgb(MUTED)),
                ),
        );

        let header = div()
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .h(px(40.0))
            .pl_3()
            .pr_2()
            .border_b_1()
            .border_color(rgb(BORDER))
            .bg(rgb(HEADER))
            .text_xs()
            .child(icon(TERMINAL).size(px(14.0)).text_color(rgb(MUTED)))
            .child(div().font_family(MONO).text_color(rgb(TEXT)).child(COMMAND))
            .child(div().flex_1())
            .child(status)
            .child(copy);

        let lines = OUTPUT[..self.shown].iter().map(|(verb, rest)| {
            div()
                .flex()
                .gap_2()
                .min_w_0()
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .justify_end()
                        .w(px(72.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(GREEN))
                        .child(*verb),
                )
                .child(div().min_w_0().truncate().text_color(rgb(TEXT)).child(*rest))
        });
        // A blinking block cursor while the command is still writing.
        let cursor = (!done).then(|| {
            div().w(px(7.0)).h(px(14.0)).ml(px(80.0)).bg(rgb(TEXT)).with_animation(
                "cursor",
                Animation::new(Duration::from_millis(1000))
                    .repeat()
                    .with_easing(pulsating_between(0.0, 1.0)),
                |this, opacity| this.opacity(opacity),
            )
        });

        let output = MessageScroller::new("output")
            .jump_on_change(self.runs)
            .flex_1()
            .min_h_0()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .font_family(MONO)
                    .text_xs()
                    .child(div().flex().gap_2().text_color(rgb(MUTED)).child("$").child(COMMAND))
                    .children(lines)
                    .children(cursor),
            );

        div()
            .w(px(540.0))
            .h(px(320.0))
            .flex()
            .flex_col()
            .rounded_lg()
            .border_1()
            .border_color(rgb(BORDER))
            .bg(rgb(BG))
            .overflow_hidden()
            .child(header)
            .child(output)
    }
}
