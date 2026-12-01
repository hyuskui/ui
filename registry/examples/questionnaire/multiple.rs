//! Multiple Selection
//!
//! A question that takes any number of answers, shown as checkboxes.
//! @order 1
//! @height 420

use gpui::{div, prelude::*, px, Context, SharedString, Window};

use crate::ui::questionnaire::{
    Questionnaire, QuestionnaireChoice, QuestionnaireProgress, QuestionnaireQuestion, QuestionnaireShortcuts, QuestionnaireState,
};
use crate::ui::toast::{toast, Toast, Toaster};

pub struct QuestionnaireMultiple {
    state: QuestionnaireState,
}

impl Default for QuestionnaireMultiple {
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

impl Render for QuestionnaireMultiple {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _ = &window;
        let questions = vec![
            QuestionnaireQuestion::new("What context should the agent inspect?")
                .description("Select every source that may affect the implementation.")
                .choice(QuestionnaireChoice::new("source", "Relevant source files"))
                .choice(QuestionnaireChoice::new("tests", "Existing tests"))
                .choice(QuestionnaireChoice::new("docs", "Architecture documentation"))
                .choice(QuestionnaireChoice::new("history", "Recent commit history"))
                .multiple(true),
        ];
        let questionnaire = Questionnaire::new("QuestionnaireMultiple", questions, &self.state)
            .progress(QuestionnaireProgress::Hidden)
            .shortcuts(QuestionnaireShortcuts::Letters)
            .submit_label("Share context")
            .on_change(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                this.state = state.clone();
                
                cx.notify();
            }))
            .on_submit(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                let _ = this;
                toast(Toast::new("Context selected").description(SharedString::from(format!("Context: {}", picked(state, 0)))), cx);
            }));

        // shadcn's preview pins the form to the bottom, 32px from the edge, so it stays put as
        // questions of different heights come and go.
        div()
            .w(px(448.0))
            .h(px(356.0))
            .flex()
            .flex_col()
            .justify_end()
            .child(questionnaire)
            .child(Toaster::new())
    }
}
