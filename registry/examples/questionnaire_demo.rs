use gpui::{div, prelude::*, px, Context, Entity, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::input::TextInput;
use crate::ui::questionnaire::{
    Questionnaire, QuestionnaireChoice, QuestionnaireQuestion, QuestionnaireState,
};

#[derive(Default)]
pub struct QuestionnaireDemo {
    state: QuestionnaireState,
    notes: Option<Entity<TextInput>>,
    submitted: bool,
}

impl Render for QuestionnaireDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let notes = self
            .notes
            .get_or_insert_with(|| cx.new(|cx| TextInput::new(cx).placeholder("Tell us more")))
            .clone();
        let theme = cx.theme();

        if self.submitted {
            let platforms = self.state.answer(1).join(", ");
            return div()
                .w(px(420.0))
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .text_base()
                        .font_weight(FontWeight::MEDIUM)
                        .child("Thanks, you're all set."),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child(format!("We'll set up a starter for {platforms}.")),
                )
                .child(
                    div().child(
                        Button::new("restart", "Start over")
                            .variant(ButtonVariant::Outline)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.state = QuestionnaireState::default();
                                this.submitted = false;
                                if let Some(notes) = this.notes.clone() {
                                    notes.update(cx, |input, cx| input.set_text("", window, cx));
                                }
                                cx.notify();
                            })),
                    ),
                )
                .into_any_element();
        }

        let questions = vec![
            QuestionnaireQuestion::new("What are you building?")
                .description("We'll tailor the starter project to it.")
                .choice(
                    QuestionnaireChoice::new("app", "An app")
                        .description("Something people install and run."),
                )
                .choice(
                    QuestionnaireChoice::new("library", "A library")
                        .description("Code other developers depend on."),
                ),
            QuestionnaireQuestion::new("Which platforms do you target?")
                .description("Pick all that apply.")
                .multiple(true)
                .choice(QuestionnaireChoice::new("macOS", "macOS"))
                .choice(QuestionnaireChoice::new("Windows", "Windows"))
                .choice(QuestionnaireChoice::new("Linux", "Linux")),
            QuestionnaireQuestion::new("Anything else we should know?")
                .description("Optional. Mention deadlines or constraints.")
                .required(false)
                .choice(QuestionnaireChoice::new("none", "Nothing else"))
                .input(notes),
        ];

        div()
            .w(px(460.0))
            .child(
                Questionnaire::new("onboarding", questions, &self.state)
                    .shortcuts(true)
                    .on_change(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                        this.state = state.clone();
                        cx.notify();
                    }))
                    .on_submit(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                        this.state = state.clone();
                        this.submitted = true;
                        cx.notify();
                    })),
            )
            .into_any_element()
    }
}
