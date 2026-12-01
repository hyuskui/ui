//! Resume
//!
//! Starts on a later question with the answers saved from a previous session; Reset changes
//! restores them.
//! @order 7
//! @height 520

use gpui::{div, prelude::*, px, Context, Entity, SharedString, Window};
use crate::ui::button::{Button, ButtonVariant};

const NOTE: &str = "Keep the existing public API stable.";

/// The draft saved in the previous session: the reader stopped on the second question.
fn saved() -> QuestionnaireState {
    let mut state = QuestionnaireState { active: 1, ..QuestionnaireState::default() };
    state.set_answer(0, ["incremental"]);
    state.set_answer(1, ["tests", "typecheck"]);
    state
}

use crate::ui::input::TextInput;
use crate::ui::questionnaire::{
    Questionnaire, QuestionnaireChoice, QuestionnaireQuestion, QuestionnaireState,
};
use crate::ui::toast::{toast, Toast, Toaster};

pub struct QuestionnaireResume {
    state: QuestionnaireState,
    notes: Option<Entity<TextInput>>,
}

impl Default for QuestionnaireResume {
    fn default() -> Self {
        Self {
            state: saved(),
            notes: None,
        }
    }
}

/// The chosen value of question `ix`, or "None", like the shadcn example's toast.
fn picked(state: &QuestionnaireState, ix: usize) -> SharedString {
    let answer = state.answer(ix);
    if answer.is_empty() { "None".into() } else { answer.join(", ").into() }
}

impl Render for QuestionnaireResume {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _ = &window;
        let notes = self
            .notes
            .get_or_insert_with(|| cx.new(|cx| TextInput::new(cx).default_value(NOTE)))
            .clone();
        let questions = vec![
            QuestionnaireQuestion::new("What kind of migration is this?")
                .description("This answer was saved during the previous session.")
                .choice(QuestionnaireChoice::new("incremental", "Incremental migration"))
                .choice(QuestionnaireChoice::new("cutover", "Single cutover")),
            QuestionnaireQuestion::new("How should the migration be verified?")
                .description("These checks were selected during the previous session.")
                .choice(QuestionnaireChoice::new("tests", "Run migration tests"))
                .choice(QuestionnaireChoice::new("typecheck", "Run the typecheck"))
                .choice(QuestionnaireChoice::new("manual", "Perform a manual smoke test"))
                .multiple(true),
            QuestionnaireQuestion::new("Anything else the agent should remember?")
                .description("This note was saved with the draft.")
                .required(false)
                .input(notes.clone()),
        ];
        let questionnaire = Questionnaire::new("QuestionnaireResume", questions, &self.state)
            .action(
                Button::new("reset", "Reset changes")
                    .variant(ButtonVariant::Outline)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.state = saved();
                        if let Some(notes) = &this.notes {
                            notes.update(cx, |input, cx| input.set_text(NOTE, window, cx));
                        }
                        toast(Toast::new("Saved answers restored"), cx);
                        cx.notify();
                    })),
            )
            .submit_label("Update draft")
            .on_change(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                this.state = state.clone();
                
                cx.notify();
            }))
            .on_submit(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                let notes_text = this.notes.as_ref().map(|notes| notes.read(cx).text()).unwrap_or_default();
                toast(Toast::new("Draft updated").description(SharedString::from(format!("Migration: {} · Verification: {} · Notes: {}", picked(state, 0), picked(state, 1), notes_text))), cx);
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
