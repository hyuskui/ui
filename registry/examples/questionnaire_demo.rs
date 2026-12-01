use gpui::{div, prelude::*, px, Context, Entity, SharedString, Window};

use crate::ui::input::TextInput;
use crate::ui::questionnaire::{
    Questionnaire, QuestionnaireChoice, QuestionnaireQuestion, QuestionnaireShortcuts, QuestionnaireState,
};
use crate::ui::toast::{toast, Toast, Toaster};

pub struct QuestionnaireDemo {
    state: QuestionnaireState,
    another: Option<Entity<TextInput>>,
}

impl Default for QuestionnaireDemo {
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

impl Render for QuestionnaireDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _ = &window;
        let another = self
            .another
            .get_or_insert_with(|| cx.new(|cx| TextInput::new(cx).placeholder("Describe another feature…")))
            .clone();
        let questions = vec![
            QuestionnaireQuestion::new("What should the agent build next?")
                .description("Choose a direction or describe another task.")
                .choice(QuestionnaireChoice::new("tool-calls", "Tool call timeline").description("Show what the agent ran and what came back.").medium())
                .choice(QuestionnaireChoice::new("approvals", "Approval checkpoints").description("Ask before sensitive or destructive actions.").medium())
                .choice(QuestionnaireChoice::new("handoffs", "Sub-agent handoffs").description("Make delegated work and results easier to follow.").medium())
                .input(another.clone()),
            QuestionnaireQuestion::new("What should every progress update include?")
                .description("Select all that apply, or skip this question.")
                .choice(QuestionnaireChoice::new("progress", "Progress").medium())
                .choice(QuestionnaireChoice::new("decisions", "Decisions").medium())
                .choice(QuestionnaireChoice::new("risks", "Risks").medium())
                .choice(QuestionnaireChoice::new("next-step", "Next step").medium())
                .multiple(true)
                .required(false),
            QuestionnaireQuestion::new("When should work begin?")
                .description("Choose when the agent should begin the work.")
                .choice(QuestionnaireChoice::new("now", "Start now").medium())
                .choice(QuestionnaireChoice::new("next-cycle", "Next development cycle").medium())
                .choice(QuestionnaireChoice::new("backlog", "Add it to the backlog").medium()),
        ];
        let questionnaire = Questionnaire::new("QuestionnaireDemo", questions, &self.state)
            .shortcuts(QuestionnaireShortcuts::Letters)
            .submit_label("Save plan")
            .on_change(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                this.state = state.clone();
                
                cx.notify();
            }))
            .on_submit(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                let _ = this;
                toast(Toast::new("Agent plan saved").description(SharedString::from(format!("Direction: {} · Progress signals: {} · Timing: {}", picked(state, 0), picked(state, 1), picked(state, 2)))), cx);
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
