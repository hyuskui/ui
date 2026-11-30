//! Message
//!
//! One turn of a conversation: the reader's message, then the agent's reply with actions to copy
//! it, rate it or ask again. Copy turns into a check for a moment; retry streams a new answer.
//! @height 340

use std::time::Duration;

use gpui::{div, prelude::*, px, ClipboardItem, Context, Hsla, Task, Window};

use crate::icons::{icon, CHECK, COPY, REFRESH_CCW, THUMBS_DOWN, THUMBS_UP};
use crate::theme::ActiveTheme;
use crate::ui::avatar::{Avatar, AvatarSize};
use crate::ui::bubble::{Bubble, BubbleAlign, BubbleVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::marker::Marker;
use crate::ui::message::{Message, MessageAlign};
use crate::ui::spinner::Spinner;
use crate::ui::tooltip::Tooltip;

/// Stand-ins for a model: a pause to think, then one word per tick.
const THINKING: Duration = Duration::from_millis(700);
const WORD: Duration = Duration::from_millis(45);
/// How long the check stays after copying.
const COPIED: Duration = Duration::from_millis(1600);
/// How long a finished answer stays before the next one streams in.
const HOLD: Duration = Duration::from_millis(6000);

const QUESTION: &str = "Why does my list re-render every time I type in the search box?";

/// Retry cycles through these, as a model would phrase the answer differently each time.
const REPLIES: [&str; 2] = [
    "The filter runs inside render, so every keystroke builds a new list and every row sees \
     new props. Memoize the filtered items on the query, and give each row a stable key so \
     unchanged rows are skipped.",
    "Each keystroke updates state in the parent, and the list is a child of that parent, so it \
     renders again. Move the query into its own component or derive the visible rows once per \
     query change, and the list only updates when its rows do.",
];

#[derive(Default)]
pub struct MessagePattern {
    attempt: usize,
    /// Words of the reply shown so far.
    shown: usize,
    stream: Option<Task<()>>,
    started: bool,
    copied: bool,
    /// Replacing it restarts the countdown, so quick double copies keep the check up.
    copy_reset: Option<Task<()>>,
    /// `Some(true)` for thumbs up, `Some(false)` for thumbs down.
    rating: Option<bool>,
    /// Counts down to the next answer; any action on the reply restarts it.
    idle: Option<Task<()>>,
}

impl MessagePattern {
    fn reply(&self) -> &'static str {
        REPLIES[self.attempt % REPLIES.len()]
    }

    fn stream_reply(&mut self, cx: &mut Context<Self>) {
        let words = self.reply().split(' ').count();
        self.shown = 0;
        self.rating = None;
        self.idle = None;
        self.stream = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(THINKING).await;
            for _ in 0..words {
                let shown = this.update(cx, |this, cx| {
                    this.shown += 1;
                    cx.notify();
                });
                if shown.is_err() {
                    return;
                }
                cx.background_executor().timer(WORD).await;
            }
            this.update(cx, |this, cx| {
                this.stream = None;
                this.hold(cx);
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn retry(&mut self, cx: &mut Context<Self>) {
        self.attempt += 1;
        self.stream_reply(cx);
    }

    /// Streams the other answer after a pause, so the preview never sits still.
    fn hold(&mut self, cx: &mut Context<Self>) {
        self.idle = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(HOLD).await;
            this.update(cx, |this, cx| this.retry(cx)).ok();
        }));
    }

    fn copy(&mut self, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(self.reply().to_string()));
        self.copied = true;
        self.hold(cx);
        self.copy_reset = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(COPIED).await;
            this.update(cx, |this, cx| {
                this.copied = false;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn rate(&mut self, up: bool, cx: &mut Context<Self>) {
        self.rating = if self.rating == Some(up) { None } else { Some(up) };
        self.hold(cx);
        cx.notify();
    }
}

impl Render for MessagePattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.started {
            self.started = true;
            self.stream_reply(cx);
        }

        let theme = cx.theme();
        let (fg, muted_fg, accent) = (theme.foreground, theme.muted_foreground, theme.accent);
        let streaming = self.stream.is_some();
        let text = self.reply().split(' ').take(self.shown).collect::<Vec<_>>().join(" ");

        // A pressed action keeps the accent fill, the way a toggle reads as on.
        let action = |id: &'static str, data: &'static [u8], pressed: bool| {
            let color: Hsla = if pressed { fg } else { muted_fg };
            Button::new(id, "")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Xs)
                .icon_only()
                .leading(icon(data).size(px(14.0)).text_color(color))
        };
        let pressed = |up: bool| self.rating == Some(up);
        let wrap =
            move |pressed: bool, button: Button| div().rounded_md().when(pressed, |this| this.bg(accent)).child(button);

        let actions =
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(
                    Tooltip::new("copy-tip", if self.copied { "Copied" } else { "Copy" }).trigger(
                        action("copy", if self.copied { CHECK } else { COPY }, self.copied)
                            .on_click(cx.listener(|this, _, _, cx| this.copy(cx))),
                    ),
                )
                .child(Tooltip::new("up-tip", "Good response").trigger(wrap(
                    pressed(true),
                    action("up", THUMBS_UP, pressed(true)).on_click(cx.listener(|this, _, _, cx| this.rate(true, cx))),
                )))
                .child(
                    Tooltip::new("down-tip", "Bad response").trigger(wrap(
                        pressed(false),
                        action("down", THUMBS_DOWN, pressed(false))
                            .on_click(cx.listener(|this, _, _, cx| this.rate(false, cx))),
                    )),
                )
                .child(Tooltip::new("retry-tip", "Regenerate").trigger(
                    action("retry", REFRESH_CCW, false).on_click(cx.listener(|this, _, _, cx| this.retry(cx))),
                ))
                .when(self.rating.is_some(), |this| {
                    this.child(div().ml_1().child("Thanks for the feedback"))
                });

        let reply = Message::new()
            .avatar(Avatar::new("AI").size(AvatarSize::Sm))
            .header("Assistant")
            .map(|this| {
                if text.is_empty() {
                    this.child(
                        Marker::new("thinking")
                            .icon(Spinner::new().color(muted_fg))
                            .shimmer(true)
                            .child("Thinking..."),
                    )
                } else {
                    this.child(Bubble::new("reply").variant(BubbleVariant::Muted).child(text))
                }
            })
            // The actions only make sense on a finished answer.
            .when(!streaming, |this| this.footer(actions));

        div()
            .w(px(520.0))
            .h(px(300.0))
            .flex()
            .flex_col()
            .gap_4()
            .child(
                Message::new()
                    .align(MessageAlign::End)
                    .child(Bubble::new("question").align(BubbleAlign::End).child(QUESTION)),
            )
            .child(reply)
    }
}
