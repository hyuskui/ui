//! Explicit Skip
//!
//! An optional question gets a Skip button.
//! @order 3
//! @height 520

use gpui::{div, prelude::*, px, Context, Entity, SharedString, Window};

use crate::ui::input::TextInput;
use crate::ui::questionnaire::{
    Questionnaire, QuestionnaireChoice, QuestionnaireQuestion, QuestionnaireState,
};
use crate::ui::toast::{toast, Toast, Toaster};

pub struct QuestionnaireSkip {
    state: QuestionnaireState,
    another: Option<Entity<TextInput>>,
}

impl Default for QuestionnaireSkip {
    fn default() -> Self {
        Self {
            state: QuestionnaireState::default(),
            another: None,
        }
    }
}

/// The chosen value of question `ix`, or "None", like the shadcn example's toast.
fn picked(state: &QuestionnaireState, ix: usize) -> SharedString {
    let answer = state.answer(ix);
    if answer.is_empty() { "None".into() } else { answer.join(", ").into() }
}

impl Render for QuestionnaireSkip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _ = &window;
        let another = self
            .another
            .get_or_insert_with(|| cx.new(|cx| TextInput::new(cx).placeholder("Describe another constraint…")))
            .clone();
        let questions = vec![
            QuestionnaireQuestion::new("What kind of change is this?")
                .description("Choose the category that best describes the work.")
                .choice(QuestionnaireChoice::new("feature", "New feature"))
                .choice(QuestionnaireChoice::new("fix", "Bug fix"))
                .choice(QuestionnaireChoice::new("refactor", "Refactor")),
            QuestionnaireQuestion::new("Are there any implementation constraints?")
                .description("Answer if needed, or intentionally skip this question.")
                .choice(QuestionnaireChoice::new("no-dependencies", "Do not add dependencies"))
                .choice(QuestionnaireChoice::new("no-migrations", "Do not change the database"))
                .choice(QuestionnaireChoice::new("preserve-api", "Preserve the public API"))
                .required(false)
                .input(another.clone()),
            QuestionnaireQuestion::new("How should the work be reviewed?")
                .description("Choose the checks the agent should complete before handoff.")
                .choice(QuestionnaireChoice::new("tests", "Run the test suite"))
                .choice(QuestionnaireChoice::new("diff", "Review the final diff"))
                .choice(QuestionnaireChoice::new("both", "Tests and diff review")),
        ];
        let questionnaire = Questionnaire::new("QuestionnaireSkip", questions, &self.state)
            .submit_label("Submit brief")
            .on_change(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                this.state = state.clone();
                
                cx.notify();
            }))
            .on_submit(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                let _ = this;
                toast(Toast::new("Agent brief submitted").description(SharedString::from(format!("Task: {} · Constraints: {} · Review: {}", picked(state, 0), picked(state, 1), picked(state, 2)))), cx);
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
