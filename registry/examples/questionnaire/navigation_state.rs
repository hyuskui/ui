//! Navigation State
//!
//! Next stays disabled until the question is answered.
//! @order 9
//! @height 480

use gpui::{div, prelude::*, px, Context, SharedString, Window};
use crate::ui::button::ButtonVariant;
use crate::ui::questionnaire::{
    Questionnaire, QuestionnaireChoice, QuestionnaireQuestion, QuestionnaireState,
};
use crate::ui::toast::{toast, Toast, Toaster};

pub struct QuestionnaireNavigationState {
    state: QuestionnaireState,
}

impl Default for QuestionnaireNavigationState {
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

impl Render for QuestionnaireNavigationState {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _ = &window;
        let questions = vec![
            QuestionnaireQuestion::new("What may the agent modify?")
                .description("Next is intentionally disabled until an answer is selected.")
                .choice(QuestionnaireChoice::new("files", "Project files"))
                .choice(QuestionnaireChoice::new("tests", "Project files and tests"))
                .choice(QuestionnaireChoice::new("config", "Files, tests, and configuration")),
            QuestionnaireQuestion::new("What must pass before completion?")
                .choice(QuestionnaireChoice::new("tests", "Tests"))
                .choice(QuestionnaireChoice::new("types", "Tests and types"))
                .choice(QuestionnaireChoice::new("all", "Tests, types, and visual QA")),
        ];
        let questionnaire = Questionnaire::new("QuestionnaireNavigationState", questions, &self.state)
            .hold_until_answered(true)
            .next_variant(ButtonVariant::Secondary)
            .submit_label("Save permissions")
            .on_change(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                this.state = state.clone();
                
                cx.notify();
            }))
            .on_submit(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                let _ = this;
                toast(Toast::new("Permissions saved").description(SharedString::from(format!("Permission: {} · Verification: {}", picked(state, 0), picked(state, 1)))), cx);
            }));

        // shadcn's preview pins the form to the bottom, 32px from the edge, so it stays put as
        // questions of different heights come and go.
        div()
            .w(px(448.0))
            .h(px(416.0))
            .flex()
            .flex_col()
            .justify_end()
            .child(questionnaire)
            .child(Toaster::new())
    }
}
