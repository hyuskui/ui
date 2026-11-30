//! Stack Trace
//!
//! A failed tool call and where it broke. Your code's frames come first at full contrast; the
//! library frames below them are dimmed and folded away until asked for.
//! @height 470

use std::time::Duration;

use gpui::{
    ClickEvent, ClipboardItem, Context, FontWeight, Task, Transformation, Window, div, prelude::*, px, radians,
};

use crate::icons::{CHECK, CHEVRON_RIGHT, COPY, FILE_CODE, OCTAGON_X, TERMINAL, icon};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::collapsible::Collapsible;
use crate::ui::tooltip::Tooltip;
use crate::ui::trace::{Trace, TraceLine, TraceStatus};

const MONO: &str = "Geist Mono";
/// How long the command runs before it fails, and how long the trace stays up.
const RUN: Duration = Duration::from_millis(1600);
const HOLD: Duration = Duration::from_millis(7000);
const COPIED_FOR: Duration = Duration::from_secs(2);

const ERROR_TYPE: &str = "TypeError";
const MESSAGE: &str = "Cannot read properties of undefined (reading 'id')";

/// (function, location). The first frame is where it threw.
const APP_FRAMES: [(&str, &str); 3] = [
    ("getSession", "src/auth/session.ts:42:18"),
    ("requireUser", "src/auth/middleware.ts:17:24"),
    ("listProjects", "src/routes/api/projects.ts:9:3"),
];
const LIBRARY_FRAMES: [(&str, &str); 6] = [
    ("Layer.handle", "express/lib/router/layer.js:95:5"),
    ("next", "express/lib/router/route.js:149:13"),
    ("Route.dispatch", "express/lib/router/route.js:119:3"),
    ("Layer.handle", "express/lib/router/layer.js:95:5"),
    ("router.process_params", "express/lib/router/index.js:346:12"),
    ("processTicksAndRejections", "node:internal/process/task_queues:95:5"),
];

/// A seed script that throws, shown with its stack, then run again.
#[derive(Default)]
pub struct StackTracePattern {
    failed: bool,
    show_library: bool,
    copied: bool,
    ticker: Option<Task<()>>,
    copy_reset: Option<Task<()>>,
}

impl StackTracePattern {
    fn copy(&mut self, cx: &mut Context<Self>) {
        let frames = APP_FRAMES
            .iter()
            .chain(LIBRARY_FRAMES.iter())
            .map(|(function, location)| format!("    at {function} ({location})"))
            .collect::<Vec<_>>()
            .join("\n");
        cx.write_to_clipboard(ClipboardItem::new_string(format!("{ERROR_TYPE}: {MESSAGE}\n{frames}")));
        self.copied = true;
        cx.notify();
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

impl Render for StackTracePattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.ticker.is_none() {
            self.ticker = Some(cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(RUN).await;
                    if this
                        .update(cx, |this, cx| {
                            this.failed = true;
                            cx.notify();
                        })
                        .is_err()
                    {
                        break;
                    }
                    cx.background_executor().timer(HOLD).await;
                    let restarted = this.update(cx, |this, cx| {
                        this.failed = false;
                        this.show_library = false;
                        cx.notify();
                    });
                    if restarted.is_err() {
                        break;
                    }
                }
            }));
        }

        let theme = cx.theme();
        let call = if self.failed {
            TraceLine::new("call", "Command failed with exit code 1")
                .icon(TERMINAL)
                .status(TraceStatus::Error)
        } else {
            TraceLine::new("call", "Running pnpm seed")
                .icon(TERMINAL)
                .status(TraceStatus::Running)
        };

        let frame = |id: &'static str, ix: usize, (function, location): (&str, &str), app: bool| {
            let function = function.to_string();
            let location = location.to_string();
            div()
                .id((id, ix))
                .flex()
                .items_center()
                .gap_2()
                .h(px(28.0))
                .px_2()
                .rounded_md()
                .hover(|style| style.bg(theme.accent))
                .when(!app, |this| this.opacity(0.55))
                .child(icon(FILE_CODE).size(px(14.0)).text_color(if app {
                    theme.foreground
                } else {
                    theme.muted_foreground
                }))
                .child(
                    div()
                        .flex_none()
                        .font_family(MONO)
                        .text_xs()
                        .text_color(theme.foreground)
                        .when(app, |this| this.font_weight(FontWeight::MEDIUM))
                        .child(function),
                )
                .child(div().flex_1())
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .font_family(MONO)
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(location),
                )
        };

        let header = div()
            .flex()
            .items_start()
            .gap_3()
            .p_3()
            .border_b_1()
            .border_color(theme.border)
            .bg(theme.destructive.opacity(0.06))
            .child(icon(OCTAGON_X).mt(px(2.0)).text_color(theme.destructive))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.destructive)
                            .child(ERROR_TYPE),
                    )
                    .child(
                        div()
                            .font_family(MONO)
                            .text_xs()
                            .text_color(theme.foreground)
                            .child(MESSAGE),
                    ),
            )
            .child(
                Tooltip::new("copy-tip", if self.copied { "Copied" } else { "Copy stack trace" }).trigger(
                    Button::new("copy", "")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Xs)
                        .icon_only()
                        .leading(
                            icon(if self.copied { CHECK } else { COPY })
                                .size(px(14.0))
                                .text_color(theme.muted_foreground),
                        )
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.copy(cx))),
                ),
            );

        let toggle = div()
            .id("toggle")
            .flex()
            .items_center()
            .gap_2()
            .h(px(28.0))
            .px_2()
            .rounded_md()
            .text_xs()
            .text_color(theme.muted_foreground)
            .hover(|style| style.bg(theme.accent).text_color(theme.foreground))
            .child(
                icon(CHEVRON_RIGHT)
                    .size(px(14.0))
                    .text_color(theme.muted_foreground)
                    .when(self.show_library, |this| {
                        this.with_transformation(Transformation::rotate(radians(std::f32::consts::FRAC_PI_2)))
                    }),
            )
            .child(if self.show_library {
                format!("Hide {} library frames", LIBRARY_FRAMES.len())
            } else {
                format!("Show {} more frames", LIBRARY_FRAMES.len())
            });

        let frames = div()
            .flex()
            .flex_col()
            .p_1p5()
            .children(APP_FRAMES.iter().enumerate().map(|(ix, f)| frame("app", ix, *f, true)))
            .child(
                Collapsible::new("library", self.show_library)
                    .trigger(toggle)
                    .content(
                        div().flex().flex_col().children(
                            LIBRARY_FRAMES
                                .iter()
                                .enumerate()
                                .map(|(ix, f)| frame("lib", ix, *f, false)),
                        ),
                    )
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.show_library = *open;
                        cx.notify();
                    })),
            );

        let card = div()
            .w_full()
            .rounded_lg()
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .overflow_hidden()
            .child(header)
            .child(frames);

        div()
            .w(px(520.0))
            .h(px(420.0))
            .flex()
            .flex_col()
            .gap_3()
            .child(Trace::new().child(call))
            .when(self.failed, |this| this.child(card))
    }
}
