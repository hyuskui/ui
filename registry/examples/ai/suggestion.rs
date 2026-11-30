//! Suggestion
//!
//! Prompts the reader can send with one click, for an empty chat or a follow-up. Pick one and it is
//! sent as a message.
//! @height 300

use std::time::Duration;

use gpui::{div, prelude::*, px, Context, SharedString, Task, Window};

use crate::theme::ActiveTheme;
use crate::ui::bubble::{Bubble, BubbleAlign};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::marker::Marker;
use crate::ui::message::{Message, MessageAlign};
use crate::ui::spinner::Spinner;

/// How long a sent prompt stays before the chat clears again.
const HOLD: Duration = Duration::from_millis(3500);

const SUGGESTIONS: [&str; 6] = [
    "Explain this codebase",
    "Write tests for the parser",
    "Find the slowest query",
    "Summarize open issues",
    "Draft release notes",
    "Review my last commit",
];

#[derive(Default)]
pub struct SuggestionPattern {
    sent: Option<SharedString>,
    /// Replacing it restarts the countdown when another prompt is picked.
    reset: Option<Task<()>>,
}

impl SuggestionPattern {
    fn send(&mut self, prompt: &'static str, cx: &mut Context<Self>) {
        self.sent = Some(prompt.into());
        self.reset = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(HOLD).await;
            this.update(cx, |this, cx| {
                this.sent = None;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }
}

impl Render for SuggestionPattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted_fg = cx.theme().muted_foreground;

        let chips = SUGGESTIONS.into_iter().enumerate().map(|(ix, prompt)| {
            Button::new(("suggestion", ix), prompt)
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .rounded_full()
                .on_click(cx.listener(move |this, _, _, cx| this.send(prompt, cx)))
        });

        // The transcript keeps its height whether or not a prompt is showing, so the chips
        // below never move.
        let transcript =
            div()
                .h(px(112.0))
                .flex()
                .flex_col()
                .justify_end()
                .gap_3()
                .map(|this| match self.sent.clone() {
                    Some(prompt) => this
                        .child(
                            Message::new()
                                .align(MessageAlign::End)
                                .child(Bubble::new("sent").align(BubbleAlign::End).child(prompt)),
                        )
                        .child(
                            Marker::new("thinking")
                                .icon(Spinner::new().color(muted_fg))
                                .shimmer(true)
                                .child("Thinking..."),
                        ),
                    None => this.child(div().text_sm().text_color(muted_fg).child("What can I help you with?")),
                });

        div()
            .w(px(480.0))
            .h(px(260.0))
            .flex()
            .flex_col()
            .gap_4()
            .child(transcript)
            .child(div().flex().flex_wrap().gap_2().children(chips))
    }
}
