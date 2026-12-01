//! Custom Progress
//!
//! A segmented bar above the checkpoint count, drawn from the current step and the total.
//! @order 10
//! @height 520

use gpui::{div, prelude::*, px, Context, SharedString, Window};
use crate::theme::ActiveTheme;
use crate::ui::questionnaire::{
    Questionnaire, QuestionnaireChoice, QuestionnaireProgress, QuestionnaireQuestion, QuestionnaireState,
};
use crate::ui::toast::{toast, Toast, Toaster};

pub struct QuestionnaireProgressExample {
    state: QuestionnaireState,
}

impl Default for QuestionnaireProgressExample {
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

impl Render for QuestionnaireProgressExample {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _ = &window;
        let questions = vec![
            QuestionnaireQuestion::new("How large is the change?")
                .choice(QuestionnaireChoice::new("small", "Small patch"))
                .choice(QuestionnaireChoice::new("medium", "Feature-sized change"))
                .choice(QuestionnaireChoice::new("large", "Cross-package change")),
            QuestionnaireQuestion::new("How should commits be organized?")
                .choice(QuestionnaireChoice::new("single", "Single commit"))
                .choice(QuestionnaireChoice::new("logical", "Logical commits"))
                .choice(QuestionnaireChoice::new("squash", "Squash before review")),
            QuestionnaireQuestion::new("Which tests should run?")
                .choice(QuestionnaireChoice::new("targeted", "Targeted tests"))
                .choice(QuestionnaireChoice::new("package", "Package suite"))
                .choice(QuestionnaireChoice::new("workspace", "Full workspace")),
            QuestionnaireQuestion::new("How should the work be delivered?")
                .choice(QuestionnaireChoice::new("patch", "Patch only"))
                .choice(QuestionnaireChoice::new("commit", "Committed locally"))
                .choice(QuestionnaireChoice::new("branch", "Push a review branch")),
        ];
        let questionnaire = Questionnaire::new("QuestionnaireProgressExample", questions, &self.state)
            .progress(QuestionnaireProgress::custom(|current, total, cx| {
                let theme = cx.theme();
                div()
                    .w_full()
                    .child(div().mb_2().flex().gap_1p5().children((0..total).map(|ix| {
                        div()
                            .h(px(6.0))
                            .flex_1()
                            .rounded_full()
                            .bg(if ix < current { theme.primary } else { theme.muted })
                    })))
                    .child(format!("Checkpoint {current} of {total}"))
                    .into_any_element()
            }))
            .submit_label("Finish plan")
            .on_change(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                this.state = state.clone();
                
                cx.notify();
            }))
            .on_submit(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                let _ = this;
                toast(Toast::new("Pull request plan ready").description(SharedString::from(format!("Scope: {} · Commits: {} · Tests: {} · Delivery: {}", picked(state, 0), picked(state, 1), picked(state, 2), picked(state, 3)))), cx);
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
