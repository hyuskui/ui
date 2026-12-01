//! Conditional Items
//!
//! Choosing a cloud runtime adds an environment question to the flow.
//! @order 8
//! @height 520

use gpui::{div, prelude::*, px, Context, SharedString, Window};

use crate::ui::questionnaire::{
    Questionnaire, QuestionnaireChoice, QuestionnaireQuestion, QuestionnaireState,
};
use crate::ui::toast::{toast, Toast, Toaster};

pub struct QuestionnaireConditional {
    state: QuestionnaireState,
}

impl Default for QuestionnaireConditional {
    fn default() -> Self {
        Self {
            state: { let mut state = QuestionnaireState::default(); state.set_answer(0, ["local"]); state },
        }
    }
}

/// The chosen value of question `ix`, or "None", like the shadcn example's toast.
fn picked(state: &QuestionnaireState, ix: usize) -> SharedString {
    let answer = state.answer(ix);
    if answer.is_empty() { "None".into() } else { answer.join(", ").into() }
}

impl Render for QuestionnaireConditional {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _ = &window;
        let questions = vec![
            QuestionnaireQuestion::new("Where should the agent run?")
                .description("Cloud runs add an environment question to this flow.")
                .choice(QuestionnaireChoice::new("local", "Local workspace"))
                .choice(QuestionnaireChoice::new("cloud", "Cloud workspace")),
            QuestionnaireQuestion::new("Which cloud environment should it use?")
                .choice(QuestionnaireChoice::new("preview", "Preview"))
                .choice(QuestionnaireChoice::new("staging", "Staging"))
                .choice(QuestionnaireChoice::new("isolated", "Isolated sandbox"))
                .disabled(self.state.answer(0).first().map(|value| value.as_ref()) != Some("cloud")),
            QuestionnaireQuestion::new("When should the agent request approval?")
                .choice(QuestionnaireChoice::new("writes", "Before writing files"))
                .choice(QuestionnaireChoice::new("commands", "Before running commands"))
                .choice(QuestionnaireChoice::new("sensitive", "Only for sensitive actions")),
        ];
        let questionnaire = Questionnaire::new("QuestionnaireConditional", questions, &self.state)
            .submit_label("Save execution plan")
            .on_change(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                this.state = state.clone();
                
                cx.notify();
            }))
            .on_submit(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                let _ = this;
                toast(Toast::new("Execution plan saved").description(SharedString::from(format!("Runtime: {} · Environment: {} · Approval: {}", picked(state, 0), if picked(state, 0) == "cloud" { picked(state, 1) } else { "Not applicable".into() }, picked(state, 2)))), cx);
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
