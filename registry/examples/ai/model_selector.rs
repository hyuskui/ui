//! Model Selector
//!
//! Picks the model that answers and how hard it thinks. Each model says what it is good at, so the
//! choice is about the task rather than the name.
//! @height 300

use gpui::{div, prelude::*, px, Context, FontWeight, Window};

use crate::icons::{icon, CHECK, CHEVRON_DOWN, SPARKLES};
use crate::theme::ActiveTheme;
use crate::ui::popover::{Align, Popover};
use crate::ui::toggle::{ToggleSize, ToggleVariant};
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupMode};

const MODELS: [(&str, &str); 3] = [
    ("Opus 5.5", "Most capable, for complex and long-running work"),
    ("Sonnet 5.5", "Fast and smart, for everyday tasks"),
    ("Haiku 5.5", "Fastest, for quick answers and simple edits"),
];

#[derive(Clone, Copy, Default, PartialEq)]
enum Effort {
    Low,
    /// The usual starting point.
    #[default]
    Medium,
    High,
}

const EFFORTS: [(Effort, &str, &str); 3] = [
    (Effort::Low, "Low", "Answers right away"),
    (Effort::Medium, "Medium", "Thinks briefly before answering"),
    (Effort::High, "High", "Takes longer to reason through hard problems"),
];

const WIDTH: f32 = 420.0;

#[derive(Default)]
pub struct ModelSelectorPattern {
    /// Index into `MODELS`.
    model: usize,
    effort: Effort,
    open: bool,
}

impl Render for ModelSelectorPattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (fg, muted_fg, border, input, bg, accent, radius) = (
            theme.foreground,
            theme.muted_foreground,
            theme.border,
            theme.input,
            theme.background,
            theme.accent,
            theme.radius,
        );
        let (model, model_note) = MODELS[self.model];
        let effort_ix = EFFORTS
            .iter()
            .position(|(effort, ..)| *effort == self.effort)
            .unwrap_or(1);
        let (_, effort, effort_note) = EFFORTS[effort_ix];

        let label = |text: &'static str| {
            div()
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .text_color(fg)
                .child(text)
        };

        // Popover owns the click, so the trigger is only drawn here.
        let trigger = div()
            .w(px(WIDTH))
            .h(px(36.0))
            .flex()
            .items_center()
            .gap_2()
            .px_3()
            .rounded(radius)
            .border_1()
            .border_color(input)
            .bg(bg)
            .shadow_xs()
            .cursor_pointer()
            .hover(move |style| style.bg(accent))
            .text_sm()
            .child(icon(SPARKLES).text_color(muted_fg))
            .child(div().flex_1().text_color(fg).child(model))
            .child(icon(CHEVRON_DOWN).text_color(muted_fg));

        let rows = MODELS.into_iter().enumerate().map(|(ix, (name, note))| {
            div()
                .id(("model", ix))
                .flex()
                .items_center()
                .gap_3()
                .px_2()
                .py_1p5()
                .rounded(radius - px(2.0))
                .cursor_pointer()
                .hover(move |style| style.bg(accent))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.model = ix;
                    this.open = false;
                    cx.notify();
                }))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(name))
                        .child(div().text_xs().text_color(muted_fg).child(note)),
                )
                .when(ix == self.model, |this| {
                    this.child(icon(CHECK).size(px(14.0)).text_color(fg))
                })
        });

        div()
            .w(px(WIDTH))
            .h(px(260.0))
            .flex()
            .flex_col()
            .gap_2()
            .child(label("Model"))
            .child(
                Popover::new("model", self.open)
                    .align(Align::Start)
                    .width(px(WIDTH))
                    .padded(false)
                    .trigger(trigger)
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.open = *open;
                        cx.notify();
                    }))
                    .child(div().flex().flex_col().p_1().children(rows)),
            )
            .child(div().text_xs().text_color(muted_fg).child(model_note))
            .child(div().h(px(8.0)))
            .child(label("Effort"))
            // In a row so the group hugs its items instead of stretching across the column.
            .child(div().flex().child(
                ToggleGroup::new("effort", ToggleGroupMode::Single)
                    .variant(ToggleVariant::Outline)
                    .size(ToggleSize::Sm)
                    .selected([effort_ix])
                    .item(EFFORTS[0].1)
                    .item(EFFORTS[1].1)
                    .item(EFFORTS[2].1)
                    .on_change(cx.listener(|this, selected: &Vec<usize>, _, cx| {
                        // Pressing the active item would clear it; a model always has an effort.
                        if let Some(&ix) = selected.first() {
                            this.effort = EFFORTS[ix].0;
                            cx.notify();
                        }
                    })),
            ))
            .child(div().text_xs().text_color(muted_fg).child(effort_note))
            .child(
                div()
                    .mt_auto()
                    .pt_3()
                    .border_t_1()
                    .border_color(border)
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_sm()
                    .text_color(muted_fg)
                    .child("Replies with")
                    .child(div().text_color(fg).font_weight(FontWeight::MEDIUM).child(model))
                    .child("at")
                    .child(div().text_color(fg).font_weight(FontWeight::MEDIUM).child(effort))
                    .child("effort"),
            )
    }
}
