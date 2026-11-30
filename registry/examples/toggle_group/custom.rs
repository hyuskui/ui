//! Custom
//!
//! Items take any element, so a font weight picker can preview each weight above its name.
//! @order 6

use gpui::{div, prelude::*, px, Context, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::toggle::ToggleVariant;
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupMode};

const WEIGHTS: [(&str, FontWeight); 4] = [
    ("Light", FontWeight::LIGHT),
    ("Normal", FontWeight::NORMAL),
    ("Medium", FontWeight::MEDIUM),
    ("Bold", FontWeight::BOLD),
];

pub struct ToggleGroupCustom {
    selected: Vec<usize>,
}

// "Normal" starts selected, so `Default` is written out instead of derived.
impl Default for ToggleGroupCustom {
    fn default() -> Self {
        Self { selected: vec![1] }
    }
}

impl Render for ToggleGroupCustom {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let weight = WEIGHTS[self.selected.first().copied().unwrap_or(1)].0;
        let group = WEIGHTS.iter().fold(
            ToggleGroup::new("toggle-group-custom", ToggleGroupMode::Single)
                .variant(ToggleVariant::Outline)
                .spacing(px(8.0))
                .selected(self.selected.clone()),
            |group, &(name, weight)| {
                group.item(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .w(px(48.0))
                        .py_2()
                        .child(div().text_xl().font_weight(weight).child("Aa"))
                        .child(div().text_xs().font_weight(FontWeight::NORMAL).child(name)),
                )
            },
        );

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(div().text_sm().font_weight(FontWeight::MEDIUM).child("Font Weight"))
            .child(group.on_change(cx.listener(|this, selected: &Vec<usize>, _, cx| {
                // Keep one weight chosen: clicking the active item would otherwise clear it.
                if !selected.is_empty() {
                    this.selected = selected.clone();
                    cx.notify();
                }
            })))
            .child(
                div()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(format!("Headings use the {weight} weight.")),
            )
    }
}
