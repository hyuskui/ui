use std::time::Duration;

use gpui::{div, prelude::*, px, svg, Context, Entity, Subscription, Task, Window};

use crate::theme::ActiveTheme;
use crate::ui::avatar::{Avatar, AvatarSize};
use crate::ui::bubble::{Bubble, BubbleAlign, BubbleVariant};
use crate::ui::button::{Button, ButtonSize};
use crate::ui::input::{InputEvent, TextInput};
use crate::ui::marker::Marker;
use crate::ui::message::{Message, MessageAlign};
use crate::ui::message_scroller::MessageScroller;
use crate::ui::spinner::Spinner;

const ARROW_UP: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m5 12 7-7 7 7"/><path d="M12 19V5"/></svg>"#;

// Stand-ins for a model's streamed output: a pause to "think", then one word per tick.
const THINKING: Duration = Duration::from_millis(900);
const WORD: Duration = Duration::from_millis(45);

const REPLIES: [&str; 3] = [
    "Start by moving the theme tokens into one file so every component reads the same values. \
     Then replace hard-coded colors with those tokens, one component at a time, and check each \
     in light and dark mode. Finally, add a preview for each component so regressions show up \
     in review instead of in production. Most teams finish this in a week or two.",
    "Keep the scroll position owned by the transcript, not by each message. New output should \
     only move the view while the reader is at the bottom; once they scroll up to reread \
     something, leave them there and offer a way back to the latest message.",
    "Stream the reply into the last message instead of appending new rows. That keeps the \
     list stable, lets the scroller follow the growing text and avoids a flash of empty \
     bubbles while the first tokens arrive.",
];

struct ChatMessage {
    from_user: bool,
    text: String,
}

#[derive(Default)]
pub struct MessageScrollerDemo {
    messages: Vec<ChatMessage>,
    composer: Option<Entity<TextInput>>,
    /// The reply being streamed; dropping it stops the stream.
    stream: Option<Task<()>>,
    replies_sent: usize,
    _submit: Option<Subscription>,
}

impl MessageScrollerDemo {
    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(composer) = self.composer.clone() else {
            return;
        };
        let text = composer.read(cx).text();
        if text.trim().is_empty() || self.stream.is_some() {
            return;
        }
        composer.update(cx, |input, cx| input.set_text("", window, cx));
        self.messages.push(ChatMessage {
            from_user: true,
            text: text.to_string(),
        });
        self.stream_reply(cx);
    }

    fn stream_reply(&mut self, cx: &mut Context<Self>) {
        let reply = REPLIES[self.replies_sent % REPLIES.len()];
        self.replies_sent += 1;
        self.messages.push(ChatMessage {
            from_user: false,
            text: String::new(),
        });
        self.stream = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(THINKING).await;
            for word in reply.split_whitespace() {
                let appended = this.update(cx, |this, cx| {
                    if let Some(last) = this.messages.last_mut() {
                        if !last.text.is_empty() {
                            last.text.push(' ');
                        }
                        last.text.push_str(word);
                    }
                    cx.notify();
                });
                if appended.is_err() {
                    return;
                }
                cx.background_executor().timer(WORD).await;
            }
            this.update(cx, |this, cx| {
                this.stream = None;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }
}

impl Render for MessageScrollerDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.composer.is_none() {
            let composer = cx.new(|cx| TextInput::new(cx).placeholder("Send a message...").bare());
            self._submit =
                Some(
                    cx.subscribe_in(&composer, window, |this, _, event, window, cx| {
                        if let InputEvent::Submit(_) = event {
                            this.send(window, cx);
                        }
                    }),
                );
            self.composer = Some(composer);
            self.messages = vec![
                ChatMessage { from_user: true, text: "Our design system drifted. Where do we start?".into() },
                ChatMessage { from_user: false, text: "Audit what you have first: list every color, radius and spacing value in use, then group the near-duplicates.".into() },
                ChatMessage { from_user: true, text: "Done, we found 31 grays. What next?".into() },
            ];
            self.stream_reply(cx);
        }

        let theme = cx.theme();
        let (muted_fg, primary_fg) = (theme.muted_foreground, theme.primary_foreground);
        let streaming = self.stream.is_some();
        let sent = self
            .messages
            .iter()
            .filter(|message| message.from_user)
            .count();

        let rows = self.messages.iter().enumerate().map(|(ix, message)| {
            if message.from_user {
                Message::new().align(MessageAlign::End).child(
                    Bubble::new(("message", ix))
                        .align(BubbleAlign::End)
                        .child(message.text.clone()),
                )
            } else if message.text.is_empty() {
                Message::new()
                    .avatar(Avatar::new("AI").size(AvatarSize::Sm))
                    .child(
                        Marker::new(("thinking", ix))
                            .icon(Spinner::new().color(muted_fg))
                            .shimmer(true)
                            .child("Thinking..."),
                    )
            } else {
                Message::new()
                    .avatar(Avatar::new("AI").size(AvatarSize::Sm))
                    .child(
                        Bubble::new(("message", ix))
                            .variant(BubbleVariant::Muted)
                            .child(message.text.clone()),
                    )
            }
        });

        div()
            .w(px(600.0))
            .h(px(312.0))
            .flex()
            .flex_col()
            .rounded(theme.radius + px(4.0))
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .overflow_hidden()
            .child(
                MessageScroller::new("chat")
                    .flex_1()
                    .min_h_0()
                    // Sending a message brings the reader back to the end.
                    .jump_on_change(sent)
                    .children(rows),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_4()
                    .py_2()
                    .border_t_1()
                    .border_color(theme.border)
                    .child(div().flex_1().min_w_0().children(self.composer.clone()))
                    .child(
                        Button::new("send", "")
                            .size(ButtonSize::Sm)
                            .icon_only()
                            .rounded_full()
                            .disabled(streaming)
                            .leading(svg().data(ARROW_UP).size(px(16.0)).text_color(primary_fg))
                            .on_click(cx.listener(|this, _, window, cx| this.send(window, cx))),
                    ),
            )
    }
}
