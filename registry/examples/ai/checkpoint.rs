//! Checkpoint
//!
//! A saved point in the conversation. Restoring it rolls the chat and the workspace back, so
//! the turns after it fade out as discarded.
//! @height 460

use std::time::Duration;

use gpui::{div, ease_in_out, prelude::*, px, Animation, AnimationExt, Context, Task, Window};

use crate::icons::{icon, BOOKMARK, CHECK, REFRESH_CCW};
use crate::theme::ActiveTheme;
use crate::ui::bubble::{Bubble, BubbleVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::message::{Message, MessageAlign};
use crate::ui::tooltip::Tooltip;

/// How long the restored state stays up before the discarded turns come back.
const HOLD: Duration = Duration::from_millis(3500);
const FADE: Duration = Duration::from_millis(300);
/// Discarded turns stay faintly visible, so the reader sees what the restore undid.
const DISCARDED: f32 = 0.3;

/// A conversation with one checkpoint between its two exchanges.
#[derive(Default)]
pub struct CheckpointPattern {
    restored: bool,
    /// Bumped on every change so the fade replays in the new direction.
    generation: usize,
    reset: Option<Task<()>>,
}

impl CheckpointPattern {
    fn set_restored(&mut self, restored: bool, cx: &mut Context<Self>) {
        self.restored = restored;
        self.generation += 1;
        cx.notify();
    }
}

impl Render for CheckpointPattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let restored = self.restored;

        let exchange = |id: &'static str, ask: &'static str, reply: &'static str| {
            div()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    Message::new()
                        .align(MessageAlign::End)
                        .child(Bubble::new(id).child(ask)),
                )
                .child(
                    Message::new()
                        .header("Assistant")
                        .child(Bubble::new((id, 1usize)).variant(BubbleVariant::Ghost).child(reply)),
                )
        };

        let restore = Tooltip::new("restore-tip", "Restore the chat and files to this point").trigger(
            Button::new("restore", "Restore")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Xs)
                .disabled(restored)
                .leading(icon(REFRESH_CCW).size(px(12.0)).text_color(theme.foreground))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.set_restored(true, cx);
                    this.reset = Some(cx.spawn(async move |this, cx| {
                        cx.background_executor().timer(HOLD).await;
                        this.update(cx, |this, cx| this.set_restored(false, cx)).ok();
                    }));
                })),
        );

        let (mark, label) = if restored {
            (icon(CHECK), "Restored to checkpoint")
        } else {
            (icon(BOOKMARK), "Checkpoint · 2 min ago")
        };
        let line = || div().flex_1().h(px(1.0)).bg(theme.border);
        let divider = div()
            .flex()
            .items_center()
            .gap_2()
            .text_xs()
            .text_color(theme.muted_foreground)
            .child(line())
            .child(mark.size(px(12.0)).text_color(theme.muted_foreground))
            .child(label)
            .child(line())
            .child(restore);

        // Nothing to fade from on first paint.
        let settled = self.generation == 0;
        let later = div()
            .child(exchange(
                "persist",
                "Now remember the choice between launches.",
                "Saved the theme to config.toml and read it back on startup, before the first frame.",
            ))
            .with_animation(
                ("discarded", self.generation),
                Animation::new(FADE).with_easing(ease_in_out),
                move |this, t| {
                    if settled {
                        return this;
                    }
                    let (from, to) = if restored { (1.0, DISCARDED) } else { (DISCARDED, 1.0) };
                    this.opacity(from + (to - from) * t)
                },
            );

        div()
            .w(px(500.0))
            .h(px(400.0))
            .flex()
            .flex_col()
            .justify_center()
            .gap_5()
            .child(exchange(
                "toggle",
                "Add a dark mode toggle to the settings page.",
                "Added a Theme row with a switch to settings.rs and wired it to the app theme.",
            ))
            .child(divider)
            .child(later)
    }
}
