//! Animated Items
//!
//! Each question fades in and rises as it appears.
//! @order 11
//! @height 520

use gpui::{div, prelude::*, px, Context, SharedString, Window};

use crate::ui::questionnaire::{
    Questionnaire, QuestionnaireChoice, QuestionnaireQuestion, QuestionnaireState,
};
use crate::ui::toast::{toast, Toast, Toaster};

pub struct QuestionnaireAnimated {
    state: QuestionnaireState,
}

impl Default for QuestionnaireAnimated {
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

impl Render for QuestionnaireAnimated {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _ = &window;
        let questions = vec![
            QuestionnaireQuestion::new("What should the agent do?")
                .description("Choose the task for this run.")
                .choice(QuestionnaireChoice::new("implement", "Implement the requested change"))
                .choice(QuestionnaireChoice::new("debug", "Debug the current behavior"))
                .choice(QuestionnaireChoice::new("review", "Review the implementation")),
            QuestionnaireQuestion::new("How should the work be reviewed?")
                .description("Select the verification depth.")
                .choice(QuestionnaireChoice::new("targeted", "Targeted checks"))
                .choice(QuestionnaireChoice::new("complete", "Complete test suite"))
                .choice(QuestionnaireChoice::new("manual", "Tests and manual QA")),
            QuestionnaireQuestion::new("How should the result be delivered?")
                .description("Choose the final handoff format.")
                .choice(QuestionnaireChoice::new("summary", "Concise summary"))
                .choice(QuestionnaireChoice::new("diff", "Summary and changed files"))
                .choice(QuestionnaireChoice::new("handoff", "Detailed review handoff")),
        ];
        let questionnaire = Questionnaire::new("QuestionnaireAnimated", questions, &self.state)
            .animated(true)
            .submit_label("Save workflow")
            .on_change(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                this.state = state.clone();
                
                cx.notify();
            }))
            .on_submit(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                let _ = this;
                toast(Toast::new("Workflow saved").description(SharedString::from(format!("Task: {} · Review: {} · Delivery: {}", picked(state, 0), picked(state, 1), picked(state, 2)))), cx);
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
