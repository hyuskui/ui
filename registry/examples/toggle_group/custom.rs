//! Custom
//!
//! Items take any element, so a font weight picker can preview each weight above its name. `radius` rounds the large tiles like shadcn's `rounded-xl`.
//! @order 6

use gpui::{div, prelude::*, px, Context, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::toggle::{ToggleSize, ToggleVariant};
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
        let (muted, muted_fg) = (theme.muted, theme.muted_foreground);
        let class = ["font-light", "font-normal", "font-medium", "font-bold"][self.selected.first().copied().unwrap_or(1)];
        // shadcn's `size-16 rounded-xl` tiles: "Aa" in the weight over its name.
        let group = WEIGHTS.iter().fold(
            ToggleGroup::new("toggle-group-custom", ToggleGroupMode::Single)
                .variant(ToggleVariant::Outline)
                .size(ToggleSize::Lg)
                .radius(theme.radius_xl())
                .selected(self.selected.clone()),
            |group, &(name, weight)| {
                group.item(
                    div()
                        .w(px(42.0))
                        .h(px(62.0))
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap_1()
                        .child(div().text_2xl().line_height(px(24.0)).font_weight(weight).child("Aa"))
                        .child(div().text_xs().line_height(px(16.0)).whitespace_nowrap().text_color(muted_fg).child(name)),
                )
            },
        );

        div()
            .w(px(320.0))
            .flex()
            .flex_col()
            .gap_2()
            .text_sm()
            .child(div().font_weight(FontWeight::MEDIUM).line_height(px(19.25)).child("Font Weight"))
            .child(group.on_change(cx.listener(|this, selected: &Vec<usize>, _, cx| {
                // Keep one weight chosen: clicking the active item would otherwise clear it.
                if !selected.is_empty() {
                    this.selected = selected.clone();
                    cx.notify();
                }
            })))
            .child(
                div()
                    .flex()
                    .items_center()
                    .line_height(px(21.0))
                    .text_color(muted_fg)
                    .child("Use\u{a0}")
                    .child(
                        div()
                            .px_1()
                            .py(px(2.0))
                            .rounded(theme.radius_md())
                            .bg(muted)
                            .font_family("Geist Mono")
                            .child(class),
                    )
                    .child("\u{a0}to set the font weight."),
            )
    }
}
