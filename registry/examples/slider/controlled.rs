//! Controlled
//!
//! The view owns the values and shows them beside the label as the thumbs move.
//! @order 4

use gpui::{div, prelude::*, px, Context, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::slider::Slider;

pub struct SliderControlled {
    temperature: Vec<f32>,
}

// Starts at a 0.3 to 0.7 range, so `Default` is written out instead of derived.
impl Default for SliderControlled {
    fn default() -> Self {
        Self { temperature: vec![0.3, 0.7] }
    }
}

impl Render for SliderControlled {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let shown = self
            .temperature
            .iter()
            .map(|value| format!("{value:.1}"))
            .collect::<Vec<_>>()
            .join(", ");

        div()
            .flex()
            .flex_col()
            .gap_3()
            .w(px(320.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .text_sm()
                    .line_height(px(20.0))
                    // shadcn's `Label`: medium weight on a 14px line.
                    .child(div().font_weight(FontWeight::MEDIUM).line_height(px(14.0)).child("Temperature"))
                    .child(div().text_color(theme.muted_foreground).child(shown)),
            )
            .child(
                Slider::new("slider-controlled", 0.0)
                    .values(self.temperature.clone())
                    .max(1.0)
                    .step(0.1)
                    .on_values_change(cx.listener(|this, values: &Vec<f32>, _, cx| {
                        this.temperature = values.clone();
                        cx.notify();
                    })),
            )
    }
}
