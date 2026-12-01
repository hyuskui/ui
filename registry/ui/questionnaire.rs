//! A multi-step form: one question at a time, with single-choice, multiple-choice, freeform and
//! skippable questions, and Previous / Skip / Next / Submit navigation.
//!
//! The parent view owns a `QuestionnaireState` (which question is showing, the answers and
//! whether to show the "answer required" error) and stores the new state from `on_change`.

use std::rc::Rc;
use std::time::Duration;

use gpui::{
    div, prelude::*, px, svg, Animation, AnimationExt, AnyElement, App, ElementId, Entity,
    FontWeight, KeyDownEvent, SharedString, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::input::TextInput;

/// Lucide's `check`, drawn at 14px in a checked box.
const CHECK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>"#;

const LETTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const NUMBERS: &str = "123456789";

/// The enter animation of `animated`: shadcn's `fade-in-0 slide-in-from-bottom-2 duration-300`.
const ENTER: Duration = Duration::from_millis(300);
const ENTER_SLIDE: f32 = 8.0;

/// A fixed answer: a label and an optional muted description.
#[derive(Clone)]
pub struct QuestionnaireChoice {
    value: SharedString,
    label: SharedString,
    description: Option<SharedString>,
    medium: bool,
}

impl QuestionnaireChoice {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            medium: false,
        }
    }

    /// A muted line under the label.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the label in medium weight, as shadcn's demo does above a description.
    pub fn medium(mut self) -> Self {
        self.medium = true;
        self
    }
}

/// One step of the questionnaire.
#[derive(Clone)]
pub struct QuestionnaireQuestion {
    title: SharedString,
    description: Option<SharedString>,
    choices: Vec<QuestionnaireChoice>,
    multiple: bool,
    required: bool,
    disabled: bool,
    error: Option<SharedString>,
    input: Option<Entity<TextInput>>,
}

impl QuestionnaireQuestion {
    /// A required single-choice question. Add answers with `choice`.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            choices: Vec::new(),
            multiple: false,
            required: true,
            disabled: false,
            error: None,
            input: None,
        }
    }

    /// Helper text under the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn choice(mut self, choice: QuestionnaireChoice) -> Self {
        self.choices.push(choice);
        self
    }

    /// Lets the reader pick any number of choices (checkboxes instead of radios).
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// An optional question shows a Skip button and can be left empty.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Leaves the question out of the flow, e.g. one that only applies to some answers.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// An error from your own validation, shown under the choices and outlining them.
    pub fn error(mut self, error: Option<SharedString>) -> Self {
        self.error = error;
        self
    }

    /// A freeform answer under the choices, e.g. "Something else". Create the field once in
    /// your view with `cx.new(|cx| TextInput::new(cx).placeholder(...))` and keep it.
    pub fn input(mut self, input: Entity<TextInput>) -> Self {
        self.input = Some(input);
        self
    }
}

/// Where the reader is and what they've answered. Owned by the parent view.
#[derive(Clone, Default, PartialEq)]
pub struct QuestionnaireState {
    /// Index of the question being shown.
    pub active: usize,
    /// Selected choice values, per question.
    pub answers: Vec<Vec<SharedString>>,
    /// Set when the reader tried to move on from an unanswered required question.
    pub invalid: bool,
}

impl QuestionnaireState {
    /// The values chosen for question `ix`, empty if none.
    pub fn answer(&self, ix: usize) -> &[SharedString] {
        self.answers.get(ix).map(Vec::as_slice).unwrap_or(&[])
    }

    /// Sets question `ix`'s answer, e.g. to restore a saved draft.
    pub fn set_answer(&mut self, ix: usize, values: impl IntoIterator<Item = impl Into<SharedString>>) {
        if self.answers.len() <= ix {
            self.answers.resize(ix + 1, Vec::new());
        }
        self.answers[ix] = values.into_iter().map(Into::into).collect();
    }

    fn select(&mut self, ix: usize, value: SharedString, multiple: bool) {
        if self.answers.len() <= ix {
            self.answers.resize(ix + 1, Vec::new());
        }
        let answer = &mut self.answers[ix];
        if !multiple {
            *answer = vec![value];
        } else if let Some(pos) = answer.iter().position(|chosen| *chosen == value) {
            answer.remove(pos);
        } else {
            answer.push(value);
        }
        self.invalid = false;
    }
}

/// Keys that pick choices while the questionnaire has focus, shown beside each choice.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QuestionnaireShortcuts {
    #[default]
    None,
    /// A, B, C...
    Letters,
    /// 1, 2, 3...
    Numbers,
}

impl QuestionnaireShortcuts {
    fn keys(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Letters => LETTERS,
            Self::Numbers => NUMBERS,
        }
    }
}

type ProgressRender = Rc<dyn Fn(usize, usize, &App) -> AnyElement + 'static>;

/// How the reader's place is shown above the question.
#[derive(Clone, Default)]
pub enum QuestionnaireProgress {
    /// "Question 1 of 3".
    #[default]
    Text,
    /// "1 / 3".
    Fraction,
    /// Your own element, given the current question (from 1) and the total.
    Custom(ProgressRender),
    /// Nothing.
    Hidden,
}

impl QuestionnaireProgress {
    /// Your own progress element, given the current question (from 1) and the total.
    pub fn custom(render: impl Fn(usize, usize, &App) -> AnyElement + 'static) -> Self {
        Self::Custom(Rc::new(render))
    }
}

/// Where the questionnaire's parts go.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QuestionnaireLayout {
    /// Progress, question, choices and actions stacked.
    #[default]
    Plain,
    /// Inside a card: the question in its header with the progress beside it, the choices in
    /// its content and the actions in its footer.
    Card,
    /// Inside a dialog: the progress above the title, and the actions in a footer row after
    /// any `leading_action`.
    Dialog,
}

type ChangeHandler = Rc<dyn Fn(&QuestionnaireState, &mut Window, &mut App) + 'static>;

#[derive(IntoElement)]
pub struct Questionnaire {
    id: ElementId,
    questions: Vec<QuestionnaireQuestion>,
    state: QuestionnaireState,
    shortcuts: QuestionnaireShortcuts,
    progress: QuestionnaireProgress,
    layout: QuestionnaireLayout,
    error: SharedString,
    next_label: SharedString,
    submit_label: SharedString,
    next_variant: ButtonVariant,
    hold_until_answered: bool,
    animated: bool,
    leading_action: Option<AnyElement>,
    action: Option<AnyElement>,
    on_change: Option<ChangeHandler>,
    on_submit: Option<ChangeHandler>,
}

impl Questionnaire {
    pub fn new(
        id: impl Into<ElementId>,
        questions: Vec<QuestionnaireQuestion>,
        state: &QuestionnaireState,
    ) -> Self {
        Self {
            id: id.into(),
            questions,
            state: state.clone(),
            shortcuts: QuestionnaireShortcuts::None,
            progress: QuestionnaireProgress::Text,
            layout: QuestionnaireLayout::Plain,
            error: "Choose an answer to continue.".into(),
            next_label: "Next".into(),
            submit_label: "Submit".into(),
            next_variant: ButtonVariant::Default,
            hold_until_answered: false,
            animated: false,
            leading_action: None,
            action: None,
            on_change: None,
            on_submit: None,
        }
    }

    /// Keys that pick choices once the questionnaire has focus; each choice shows its key.
    pub fn shortcuts(mut self, shortcuts: QuestionnaireShortcuts) -> Self {
        self.shortcuts = shortcuts;
        self
    }

    pub fn progress(mut self, progress: QuestionnaireProgress) -> Self {
        self.progress = progress;
        self
    }

    pub fn layout(mut self, layout: QuestionnaireLayout) -> Self {
        self.layout = layout;
        self
    }

    /// The message shown when a required question is left empty.
    pub fn error_message(mut self, message: impl Into<SharedString>) -> Self {
        self.error = message.into();
        self
    }

    /// The forward button's label before the last question.
    pub fn next_label(mut self, label: impl Into<SharedString>) -> Self {
        self.next_label = label.into();
        self
    }

    /// The forward button's label on the last question.
    pub fn submit_label(mut self, label: impl Into<SharedString>) -> Self {
        self.submit_label = label.into();
        self
    }

    /// The Next button's variant, `Default` unless set.
    pub fn next_variant(mut self, variant: ButtonVariant) -> Self {
        self.next_variant = variant;
        self
    }

    /// Disables Next and Submit until the question has an answer, instead of showing an
    /// error when they're pressed early.
    pub fn hold_until_answered(mut self, hold: bool) -> Self {
        self.hold_until_answered = hold;
        self
    }

    /// Each question fades in and rises 8px as it appears.
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    /// A button at the start of the actions row, such as Cancel or Reset.
    pub fn leading_action(mut self, action: impl IntoElement) -> Self {
        self.leading_action = Some(action.into_any_element());
        self
    }

    /// A button beside Skip and Next at the end of the actions row, such as Reset.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    /// Receives the next state after a choice, Previous, Skip or Next.
    pub fn on_change(
        mut self,
        handler: impl Fn(&QuestionnaireState, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Called with the final state when Submit is pressed on the last question and it is
    /// answered (or optional). Freeform answers are read from the `TextInput`s you passed.
    pub fn on_submit(
        mut self,
        handler: impl Fn(&QuestionnaireState, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_submit = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Questionnaire {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Focus is what routes the shortcut keys here; the app has no reason to own it.
        let focus = window
            .use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let theme = cx.theme().clone();
        // Disabled questions are left out of the flow: navigation steps over them and the
        // progress doesn't count them.
        let enabled: Vec<usize> =
            (0..self.questions.len()).filter(|&ix| !self.questions[ix].disabled).collect();
        let Some(&first) = enabled.first() else {
            return div().id(self.id).into_any_element();
        };
        let active = if enabled.contains(&self.state.active) {
            self.state.active
        } else {
            enabled.iter().copied().find(|&ix| ix > self.state.active).unwrap_or(first)
        };
        let position = enabled.iter().position(|&ix| ix == active).unwrap_or(0);
        let previous_ix = position.checked_sub(1).map(|p| enabled[p]);
        let next_ix = enabled.get(position + 1).copied();
        let total = enabled.len();
        let question = self.questions[active].clone();
        let state = self.state;
        let on_change = self.on_change;
        let on_submit = self.on_submit;
        let last = next_ix.is_none();

        let answered = !state.answer(active).is_empty()
            || question
                .input
                .as_ref()
                .is_some_and(|input| !input.read(cx).text().trim().is_empty());
        let error = question.error.clone().or_else(|| state.invalid.then(|| self.error.clone()));
        let invalid = error.is_some();

        let emit = {
            let on_change = on_change.clone();
            move |next: QuestionnaireState, window: &mut Window, cx: &mut App| {
                if let Some(handler) = &on_change {
                    handler(&next, window, cx);
                }
            }
        };
        let select = {
            let emit = emit.clone();
            let state = state.clone();
            let multiple = question.multiple;
            move |value: SharedString, window: &mut Window, cx: &mut App| {
                let mut next = state.clone();
                next.select(active, value, multiple);
                emit(next, window, cx);
            }
        };

        let keys = self.shortcuts.keys();
        let choices: Vec<_> = question
            .choices
            .iter()
            .enumerate()
            .map(|(ix, choice)| {
                let checked = state.answer(active).contains(&choice.value);
                let value = choice.value.clone();
                let select = select.clone();
                let focus = focus.clone();
                // `size-4`, nudged down `--spacing(0.45)` to sit on the label's first line, or
                // 2px when the choice has a description.
                let indicator = div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .mt(px(if choice.description.is_some() { 2.0 } else { 1.8 }))
                    .size(px(16.0))
                    .border_1()
                    .map(|this| if question.multiple { this.rounded(px(4.0)) } else { this.rounded_full() })
                    .map(|this| {
                        if checked {
                            this.border_color(theme.primary).bg(theme.primary)
                        } else {
                            this.border_color(theme.input)
                        }
                    })
                    .when(checked && !question.multiple, |this| {
                        this.child(div().size(px(8.0)).rounded_full().bg(theme.primary_foreground))
                    })
                    .when(checked && question.multiple, |this| {
                        this.child(svg().data(CHECK).size(px(14.0)).text_color(theme.primary_foreground))
                    });
                // nova's shortcut key: a 20px bordered square with 10px mono text.
                let shortcut = keys.get(ix..ix + 1).map(|key| {
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .mt(px(if choice.description.is_some() { 2.0 } else { 1.8 }))
                        .ml_auto()
                        .size(px(20.0))
                        .rounded(theme.radius_md())
                        .border_1()
                        .border_color(theme.input)
                        .bg(theme.background)
                        .font_family("Geist Mono")
                        .text_size(px(10.0))
                        .line_height(px(10.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.muted_foreground)
                        .child(key)
                });

                div()
                    .id(("choice", ix))
                    .flex()
                    .items_start()
                    .gap(px(10.0))
                    .min_h(px(44.0))
                    .px_3()
                    .py(px(10.0))
                    .rounded(theme.radius_lg())
                    .border_1()
                    .text_sm()
                    .line_height(px(19.25))
                    .cursor_pointer()
                    .map(|this| {
                        if checked {
                            this.border_color(theme.primary.opacity(0.4)).bg(theme.muted)
                        } else {
                            this.border_color(if invalid { theme.destructive } else { theme.input })
                                .hover(|style| style.bg(theme.muted.opacity(0.5)))
                        }
                    })
                    .on_click(move |_, window, cx| {
                        focus.focus(window, cx);
                        select(value.clone(), window, cx);
                    })
                    .child(indicator)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .when(choice.medium, |this| this.font_weight(FontWeight::MEDIUM))
                                    .child(choice.label.clone()),
                            )
                            .children(choice.description.clone().map(|description| {
                                div().text_color(theme.muted_foreground).child(description)
                            })),
                    )
                    .children(shortcut)
            })
            .collect();

        let previous = previous_ix.map(|target| {
            let emit = emit.clone();
            let state = state.clone();
            Button::new("previous", "Previous").variant(ButtonVariant::Outline).on_click(move |_, window, cx| {
                let mut next = state.clone();
                next.active = target;
                next.invalid = false;
                emit(next, window, cx);
            })
        });
        let skip = (!question.required).then(|| {
            let emit = emit.clone();
            let state = state.clone();
            let on_submit = on_submit.clone();
            Button::new("skip", "Skip").variant(ButtonVariant::Outline).on_click(move |_, window, cx| {
                let mut next = state.clone();
                if let Some(answer) = next.answers.get_mut(active) {
                    answer.clear();
                }
                next.invalid = false;
                match next_ix {
                    Some(target) => {
                        next.active = target;
                        emit(next, window, cx);
                    }
                    None => {
                        if let Some(handler) = &on_submit {
                            handler(&next, window, cx);
                        }
                    }
                }
            })
        });
        let forward = {
            let state = state.clone();
            let required = question.required;
            let held = self.hold_until_answered && required && !answered;
            Button::new(
                if last { "submit" } else { "next" },
                if last { self.submit_label } else { self.next_label },
            )
            .variant(if last { ButtonVariant::Default } else { self.next_variant })
            .disabled(held)
            .on_click(move |_, window, cx| {
                let mut next = state.clone();
                if required && !answered {
                    next.invalid = true;
                    emit(next, window, cx);
                } else {
                    match next_ix {
                        Some(target) => {
                            next.active = target;
                            next.invalid = false;
                            emit(next, window, cx);
                        }
                        None => {
                            if let Some(handler) = &on_submit {
                                handler(&next, window, cx);
                            }
                        }
                    }
                }
            })
        };

        let shortcut_choices: Vec<SharedString> = question.choices.iter().map(|choice| choice.value.clone()).collect();

        let mut progress = match self.progress {
            QuestionnaireProgress::Hidden => None,
            QuestionnaireProgress::Text => Some(format!("Question {} of {}", position + 1, total).into_any_element()),
            QuestionnaireProgress::Fraction => Some(format!("{} / {}", position + 1, total).into_any_element()),
            QuestionnaireProgress::Custom(render) => Some(render(position + 1, total, cx)),
        }
        .map(|content| {
            div()
                .text_xs()
                .line_height(px(16.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.muted_foreground)
                .child(content)
        });

        let card = self.layout == QuestionnaireLayout::Card;
        let dialog = self.layout == QuestionnaireLayout::Dialog;
        // A card puts the progress beside the title, a dialog above it; plain stacks it on top.
        let header_progress = if card || dialog { progress.take() } else { None };
        // A card or dialog sets its own title: `CardTitle` / `DialogTitle` in medium weight.
        let title = div()
            .text_base()
            .line_height(px(22.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.foreground)
            .child(question.title.clone());
        let description = question.description.clone().map(|description| {
            div().text_sm().line_height(px(20.0)).text_color(theme.muted_foreground).child(description)
        });

        let choices = div()
            .flex()
            .flex_col()
            .gap_2()
            .children(choices)
            .children(question.input.clone().map(|input| div().w_full().child(input)))
            .when_some(error, |this, error| {
                this.child(div().mt_2().text_sm().text_color(theme.destructive).child(error))
            });

        let actions = div()
            .flex()
            .items_center()
            .gap_2()
            .w_full()
            .children(self.leading_action)
            .child(div().flex().flex_1().children(previous))
            .children(self.action)
            .children(skip)
            .child(forward);
        // In a dialog the actions sit in its footer: a muted band under a border, flush with the
        // dialog's 16px padding.
        let actions = if dialog {
            div()
                .mx(px(-16.0))
                .mb(px(-16.0))
                .p_4()
                .border_t_1()
                .border_color(theme.border)
                .bg(theme.muted.opacity(0.5))
                .rounded_b(theme.radius_xl())
                .child(actions)
        } else {
            div().child(actions)
        };

        let item = match self.layout {
            QuestionnaireLayout::Plain => div()
                .flex()
                .flex_col()
                .gap_4()
                .child(div().flex().flex_col().child(title).children(description))
                .child(choices),
            QuestionnaireLayout::Dialog => div()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .children(header_progress)
                        .child(title)
                        .children(description),
                )
                .child(choices),
            QuestionnaireLayout::Card => div()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap_2()
                        .px_4()
                        .child(div().flex().flex_col().flex_1().gap_1().child(title).children(description))
                        .children(header_progress),
                )
                .child(div().px_4().child(choices)),
        };
        let item = if self.animated {
            item.with_animation(
                ElementId::Name(format!("question-{active}").into()),
                Animation::new(ENTER).with_easing(gpui::ease_out_quint()),
                |this, t| this.opacity(t).relative().top(px(ENTER_SLIDE * (1.0 - t))),
            )
            .into_any_element()
        } else {
            item.into_any_element()
        };

        let root = div()
            .id(self.id)
            .track_focus(&focus)
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .when(self.shortcuts != QuestionnaireShortcuts::None, |this| {
                this.on_key_down(move |event: &KeyDownEvent, window, cx| {
                    // Keys typed into the freeform field belong to the field.
                    if !focus.is_focused(window) || event.keystroke.modifiers.modified() {
                        return;
                    }
                    let key = event.keystroke.key.to_ascii_uppercase();
                    let picked = keys
                        .find(key.as_str())
                        .filter(|_| key.len() == 1)
                        .and_then(|ix| shortcut_choices.get(ix).cloned());
                    if let Some(value) = picked {
                        select(value, window, cx);
                        cx.stop_propagation();
                    }
                })
            });

        if card {
            // nova's card: `rounded-xl`, a faint ring, `py-4`, and a muted footer under a border.
            return root
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .pt_4()
                        .rounded(theme.radius_xl())
                        .border_1()
                        .border_color(theme.foreground.opacity(0.1))
                        .bg(theme.card)
                        .text_color(theme.card_foreground)
                        .overflow_hidden()
                        .child(item)
                        .child(
                            div()
                                .p_4()
                                .border_t_1()
                                .border_color(theme.border)
                                .bg(theme.muted.opacity(0.5))
                                .child(actions),
                        ),
                )
                .into_any_element();
        }
        root.gap_4()
            .children(progress)
            .child(item)
            .child(actions)
            .into_any_element()
    }
}
