//! Custom Validation
//!
//! Your own rules on submit: a public answer must be complete. A failed rule shows its message
//! under the question and goes back to it.
//! @order 5
//! @height 520

use gpui::{div, prelude::*, px, Context, SharedString, Window};

use crate::ui::questionnaire::{
    Questionnaire, QuestionnaireChoice, QuestionnaireLayout, QuestionnaireProgress, QuestionnaireQuestion,
    QuestionnaireState,
};
use crate::ui::toast::{toast, Toast, Toaster};

#[derive(Default)]
pub struct QuestionnaireValidation {
    state: QuestionnaireState,
    /// Errors from the last submit, per question, cleared when that question is answered.
    errors: [Option<SharedString>; 2],
}

impl Render for QuestionnaireValidation {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let questions = vec![
            QuestionnaireQuestion::new("How much detail should the answer include?")
                .description("Choose the response depth.")
                .choice(QuestionnaireChoice::new("summary", "Concise summary"))
                .choice(QuestionnaireChoice::new("complete", "Complete answer"))
                .error(self.errors[0].clone()),
            QuestionnaireQuestion::new("Who will read the answer?")
                .description("Public answers require complete context.")
                .choice(QuestionnaireChoice::new("team", "My team"))
                .choice(QuestionnaireChoice::new("public", "Public audience"))
                .error(self.errors[1].clone()),
        ];
        let questionnaire = Questionnaire::new("questionnaire-validation", questions, &self.state)
            .layout(QuestionnaireLayout::Card)
            .progress(QuestionnaireProgress::Fraction)
            .submit_label("Validate answers")
            .on_change(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                // Answering a question clears its error.
                for ix in 0..2 {
                    if state.answer(ix) != this.state.answer(ix) {
                        this.errors[ix] = None;
                    }
                }
                this.state = state.clone();
                cx.notify();
            }))
            .on_submit(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                let detail = state.answer(0).first().cloned().unwrap_or_default();
                let audience = state.answer(1).first().cloned().unwrap_or_default();
                if audience == "public" && detail == "summary" {
                    this.errors[0] = Some("Public answers need enough context. Choose a complete answer.".into());
                    // Back to the first invalid question.
                    this.state.active = 0;
                    cx.notify();
                    return;
                }
                this.errors = [None, None];
                toast(
                    Toast::new("Agent response configured")
                        .description(SharedString::from(format!("Detail: {detail} · Audience: {audience}"))),
                    cx,
                );
                cx.notify();
            }));

        // shadcn's preview pins the form to the bottom, 32px from the edge, so it stays put as
        // questions of different heights come and go.
        div()
            .w(px(448.0))
            .h(px(456.0))
            .flex()
            .flex_col()
            .justify_end()
            .child(questionnaire)
            .child(Toaster::new())
    }
}
