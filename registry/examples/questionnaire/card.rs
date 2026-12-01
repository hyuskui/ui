//! Card
//!
//! The question in a card's header with the progress beside it, and the actions in its footer.
//! @order 12
//! @height 560

use gpui::{div, prelude::*, px, Context, SharedString, Window};

use crate::ui::questionnaire::{
    Questionnaire, QuestionnaireChoice, QuestionnaireLayout, QuestionnaireQuestion, QuestionnaireShortcuts, QuestionnaireState,
};
use crate::ui::toast::{toast, Toast, Toaster};

pub struct QuestionnaireCard {
    state: QuestionnaireState,
}

impl Default for QuestionnaireCard {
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

impl Render for QuestionnaireCard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _ = &window;
        let questions = vec![
            QuestionnaireQuestion::new("What should the agent work on?")
                .description("Choose the task that should be handled next.")
                .choice(QuestionnaireChoice::new("fix", "Fix the failing tests"))
                .choice(QuestionnaireChoice::new("refactor", "Refactor the data layer"))
                .choice(QuestionnaireChoice::new("docs", "Update the integration guide")),
            QuestionnaireQuestion::new("What should the final handoff include?")
                .description("Pick the level of detail needed for review.")
                .choice(QuestionnaireChoice::new("summary", "Summary only"))
                .choice(QuestionnaireChoice::new("files", "Summary and changed files"))
                .choice(QuestionnaireChoice::new("review", "Full review handoff")),
        ];
        let questionnaire = Questionnaire::new("QuestionnaireCard", questions, &self.state)
            .layout(QuestionnaireLayout::Card)
            .shortcuts(QuestionnaireShortcuts::Numbers)
            .submit_label("Create task")
            .on_change(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                this.state = state.clone();
                
                cx.notify();
            }))
            .on_submit(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                let _ = this;
                toast(Toast::new("Task created").description(SharedString::from(format!("Task: {} · Handoff: {}", picked(state, 0), picked(state, 1)))), cx);
            }));

        // shadcn's preview pins the form to the bottom, 32px from the edge, so it stays put as
        // questions of different heights come and go.
        div()
            .w(px(448.0))
            .h(px(496.0))
            .flex()
            .flex_col()
            .justify_end()
            .child(questionnaire)
            .child(Toaster::new())
    }
}
