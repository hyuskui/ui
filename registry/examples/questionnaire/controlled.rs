//! Controlled
//!
//! The view owns the active question, so it can show it outside the questionnaire.
//! @order 6
//! @height 520

use gpui::{div, prelude::*, px, Context, SharedString, Window};
use crate::theme::ActiveTheme;
use crate::ui::questionnaire::{
    Questionnaire, QuestionnaireChoice, QuestionnaireQuestion, QuestionnaireState,
};
use crate::ui::toast::{toast, Toast, Toaster};

pub struct QuestionnaireControlled {
    state: QuestionnaireState,
}

impl Default for QuestionnaireControlled {
    fn default() -> Self {
        Self {
            state: QuestionnaireState::default(),
        }
    }
}

/// The chosen value of question `ix`, or "None", like the shadcn example's toast.
fn picked(state: &QuestionnaireState, ix: usize) -> SharedString {
    let answer = state.answer(ix);
    if answer.is_empty() { "None".into() } else { answer.join(", ").into() }
}

impl Render for QuestionnaireControlled {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _ = &window;
        let questions = vec![
            QuestionnaireQuestion::new("What may the agent change?")
                .description("The host stores the active checkpoint while Questionnaire navigates.")
                .choice(QuestionnaireChoice::new("component", "Only the target component"))
                .choice(QuestionnaireChoice::new("tests", "Component and related tests"))
                .choice(QuestionnaireChoice::new("feature", "The complete feature area")),
            QuestionnaireQuestion::new("Which verification level should it use?")
                .choice(QuestionnaireChoice::new("targeted", "Targeted tests"))
                .choice(QuestionnaireChoice::new("package", "Package tests and typecheck"))
                .choice(QuestionnaireChoice::new("full", "Full workspace verification")),
            QuestionnaireQuestion::new("What should the agent return when finished?")
                .choice(QuestionnaireChoice::new("summary", "Concise summary"))
                .choice(QuestionnaireChoice::new("diff", "Summary with changed files"))
                .choice(QuestionnaireChoice::new("handoff", "Detailed implementation handoff")),
        ];
        let questionnaire = Questionnaire::new("QuestionnaireControlled", questions, &self.state)
            .submit_label("Save workflow")
            .on_change(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                this.state = state.clone();
                
                cx.notify();
            }))
            .on_submit(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                let _ = this;
                toast(Toast::new("Agent workflow configured").description(SharedString::from(format!("Scope: {} · Verification: {} · Output: {}", picked(state, 0), picked(state, 1), picked(state, 2)))), cx);
            }));

        let label = ["Change scope", "Verification", "Final output"][self.state.active.min(2)];
        let muted = cx.theme().muted_foreground;
        div()
            .w(px(448.0))
            .h(px(456.0))
            .relative()
            .flex()
            .flex_col()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .right_0()
                    .text_sm()
                    .text_color(muted)
                    .child(format!("Current checkpoint: {label}")),
            )
            .child(div().mt_auto().child(questionnaire))
            .child(Toaster::new())
    }
}
