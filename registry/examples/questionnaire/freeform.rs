//! Freeform Answer
//!
//! A text field under the choices for an answer that isn't listed.
//! @order 2
//! @height 420

use gpui::{div, prelude::*, px, Context, Entity, SharedString, Window};

use crate::ui::input::TextInput;
use crate::ui::questionnaire::{
    Questionnaire, QuestionnaireChoice, QuestionnaireProgress, QuestionnaireQuestion, QuestionnaireShortcuts, QuestionnaireState,
};
use crate::ui::toast::{toast, Toast, Toaster};

pub struct QuestionnaireFreeform {
    state: QuestionnaireState,
    another: Option<Entity<TextInput>>,
}

impl Default for QuestionnaireFreeform {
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

impl Render for QuestionnaireFreeform {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _ = &window;
        let another = self
            .another
            .get_or_insert_with(|| cx.new(|cx| TextInput::new(cx).placeholder("Describe another approach…")))
            .clone();
        let questions = vec![
            QuestionnaireQuestion::new("How should the agent approach this refactor?")
                .description("Choose a strategy or write a more specific instruction.")
                .choice(QuestionnaireChoice::new("incremental", "Make the smallest safe change"))
                .choice(QuestionnaireChoice::new("module", "Refactor one module at a time"))
                .choice(QuestionnaireChoice::new("rewrite", "Replace the implementation completely"))
                .input(another.clone()),
        ];
        let questionnaire = Questionnaire::new("QuestionnaireFreeform", questions, &self.state)
            .progress(QuestionnaireProgress::Hidden)
            .shortcuts(QuestionnaireShortcuts::Letters)
            .submit_label("Use this approach")
            .on_change(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                this.state = state.clone();
                
                cx.notify();
            }))
            .on_submit(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                let _ = this;
                toast(Toast::new("Approach selected").description(SharedString::from(format!("Approach: {}", picked(state, 0)))), cx);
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
