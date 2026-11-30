//! Confirmation
//!
//! The agent asks before running a tool that can't be undone. The reader approves or denies it,
//! and the card records the answer in place.
//! @height 340

use std::time::Duration;

use gpui::{div, prelude::*, px, Context, Div, FontWeight, Hsla, Svg, Task, Window};

use crate::icons::{icon, CHECK, SHIELD_ALERT, X};
use crate::theme::ActiveTheme;
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::code_block::{CodeBlock, Language};
use crate::ui::marker::Marker;
use crate::ui::spinner::Spinner;

/// How long the answer stays on the card before the request comes back.
const HOLD: Duration = Duration::from_millis(3500);

#[derive(Clone, Copy, Default, PartialEq)]
enum Answer {
    #[default]
    Pending,
    Approved,
    Denied,
}

/// A shell command waiting on the reader's approval.
#[derive(Default)]
pub struct ConfirmationPattern {
    answer: Answer,
    reset: Option<Task<()>>,
}

impl ConfirmationPattern {
    fn answer(&mut self, answer: Answer, cx: &mut Context<Self>) {
        self.answer = answer;
        // Replacing the task cancels a reset still pending from an earlier answer.
        self.reset = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(HOLD).await;
            this.update(cx, |this, cx| {
                this.answer = Answer::Pending;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }
}

impl Render for ConfirmationPattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        let footer = match self.answer {
            Answer::Pending => div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    Marker::new("waiting")
                        .icon(Spinner::new().color(theme.muted_foreground))
                        .shimmer(true)
                        .child("Waiting for approval"),
                )
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            Button::new("deny", "Deny")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .on_click(cx.listener(|this, _, _, cx| this.answer(Answer::Denied, cx))),
                        )
                        .child(
                            Button::new("approve", "Approve")
                                .size(ButtonSize::Sm)
                                .on_click(cx.listener(|this, _, _, cx| this.answer(Answer::Approved, cx))),
                        ),
                ),
            Answer::Approved => resolved(icon(CHECK).text_color(theme.foreground), "Approved", "Ran in 0.4s", theme.muted_foreground),
            Answer::Denied => resolved(
                icon(X).text_color(theme.destructive),
                "Denied",
                "The agent will look for another way",
                theme.muted_foreground,
            ),
        };

        div().w(px(460.0)).h(px(280.0)).flex().flex_col().justify_center().child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .p_4()
                .rounded_lg()
                .border_1()
                .border_color(theme.border)
                .bg(theme.card)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(icon(SHIELD_ALERT).text_color(theme.muted_foreground))
                        .child(
                            div()
                                .flex_1()
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .child("Run a shell command?"),
                        )
                        .child(Badge::new("bash").variant(BadgeVariant::Outline)),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child("The agent wants to clear the build output before rebuilding. This deletes files."),
                )
                .child(
                    CodeBlock::new("command", "rm -rf dist")
                        .language(Language::Bash)
                        .copy_button(false),
                )
                .child(footer),
        )
    }
}

/// The answer, left on the card so the transcript shows what was decided.
fn resolved(mark: Svg, label: &'static str, detail: &'static str, muted: Hsla) -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .h(px(32.0))
        .text_sm()
        .child(mark.size(px(14.0)))
        .child(div().font_weight(FontWeight::MEDIUM).child(label))
        .child(div().text_xs().text_color(muted).child(detail))
}
