//! Dialog
//!
//! A questionnaire in a dialog, with the progress above each question's title and Cancel
//! beside the actions.
//! @order 13
//! @height 320

use gpui::{div, prelude::*, Context, SharedString, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dialog::Dialog;
use crate::ui::questionnaire::{
    Questionnaire, QuestionnaireChoice, QuestionnaireLayout, QuestionnaireQuestion, QuestionnaireState,
};
use crate::ui::toast::{toast, Toast, Toaster};

#[derive(Default)]
pub struct QuestionnaireDialog {
    open: bool,
    state: QuestionnaireState,
}

impl Render for QuestionnaireDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let questions = vec![
            QuestionnaireQuestion::new("Which files are in scope?")
                .description("Choose how broadly the agent can update the workspace.")
                .choice(QuestionnaireChoice::new("component", "Component only"))
                .choice(QuestionnaireChoice::new("feature", "Complete feature directory"))
                .choice(QuestionnaireChoice::new("workspace", "Any related workspace file")),
            QuestionnaireQuestion::new("How much verification is needed?")
                .description("Choose the checks the agent should run before handoff.")
                .choice(QuestionnaireChoice::new("targeted", "Targeted tests"))
                .choice(QuestionnaireChoice::new("package", "Package tests"))
                .choice(QuestionnaireChoice::new("full", "Full workspace verification")),
        ];
        let questionnaire = Questionnaire::new("questionnaire-dialog", questions, &self.state)
            .layout(QuestionnaireLayout::Dialog)
            .submit_label("Send answer")
            .leading_action(
                Button::new("cancel", "Cancel")
                    .variant(ButtonVariant::Outline)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open = false;
                        cx.notify();
                    })),
            )
            .on_change(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                this.state = state.clone();
                cx.notify();
            }))
            .on_submit(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                this.open = false;
                let pick = |ix: usize| state.answer(ix).first().cloned().unwrap_or_else(|| "None".into());
                toast(
                    Toast::new("Clarification sent")
                        .description(SharedString::from(format!("Scope: {} · Tests: {}", pick(0), pick(1)))),
                    cx,
                );
                this.state = QuestionnaireState::default();
                cx.notify();
            }));

        div()
            .child(
                Dialog::new("questionnaire-dialog-modal", self.open)
                    .trigger(Button::new("open-clarification", "Open clarification").variant(ButtonVariant::Outline))
                    .show_close_button(false)
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.open = *open;
                        cx.notify();
                    }))
                    .child(questionnaire),
            )
            .child(Toaster::new())
    }
}
