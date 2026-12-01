//! Shortcuts
//!
//! Letter or number keys pick a choice while the questionnaire has focus; each choice shows
//! its key. The select switches between them.
//! @order 4
//! @height 480

use gpui::{div, prelude::*, px, Context, SharedString, Window};

use crate::ui::questionnaire::{
    Questionnaire, QuestionnaireChoice, QuestionnaireProgress, QuestionnaireQuestion, QuestionnaireShortcuts,
    QuestionnaireState,
};
use crate::ui::select::{Select, SelectOption};
use crate::ui::toast::{toast, Toast, Toaster};

pub struct QuestionnaireShortcutsExample {
    state: QuestionnaireState,
    mode: SharedString,
    open: bool,
}

impl Default for QuestionnaireShortcutsExample {
    fn default() -> Self {
        Self { state: QuestionnaireState::default(), mode: "letters".into(), open: false }
    }
}

impl Render for QuestionnaireShortcutsExample {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shortcuts = match self.mode.as_ref() {
            "letters" => QuestionnaireShortcuts::Letters,
            "numbers" => QuestionnaireShortcuts::Numbers,
            _ => QuestionnaireShortcuts::None,
        };
        let question = QuestionnaireQuestion::new("What should the agent do next?")
            .description("Use the displayed shortcut or navigate with the keyboard.")
            .choice(QuestionnaireChoice::new("inspect", "Inspect the implementation"))
            .choice(QuestionnaireChoice::new("tests", "Run the relevant tests"))
            .choice(QuestionnaireChoice::new("patch", "Prepare the patch"));
        let questionnaire = Questionnaire::new("questionnaire-shortcuts", vec![question], &self.state)
            .progress(QuestionnaireProgress::Hidden)
            .shortcuts(shortcuts)
            .submit_label("Confirm action")
            .on_change(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                this.state = state.clone();
                cx.notify();
            }))
            .on_submit(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                let action = state.answer(0).first().cloned().unwrap_or_else(|| "None".into());
                toast(
                    Toast::new("Next action selected")
                        .description(SharedString::from(format!("Action: {action} · Shortcuts: {}", this.mode))),
                    cx,
                );
            }));

        // The select sits in the top corner; the questionnaire is pushed to the bottom.
        div()
            .relative()
            .w(px(448.0))
            .h(px(416.0))
            .flex()
            .flex_col()
            .child(
                div().absolute().top_0().right_0().child(
                    Select::new("shortcut-style", Some(self.mode.clone()), self.open)
                        .option(SelectOption::new("none", "No shortcuts"))
                        .option(SelectOption::new("letters", "Letters"))
                        .option(SelectOption::new("numbers", "Numbers"))
                        .width(px(140.0))
                        .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                            this.mode = value.clone();
                            this.open = false;
                            cx.notify();
                        }))
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.open = *open;
                            cx.notify();
                        })),
                ),
            )
            .child(div().mt_auto().child(questionnaire))
            .child(Toaster::new())
    }
}
