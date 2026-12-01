//! Slider
//!
//! A `Slider` in a `Field`, with the description echoing the current value.
//! @order 4

use gpui::{div, prelude::*, px, Context, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::slider::Slider;

pub struct FieldSlider {
    range: Vec<f32>,
}

// Starts on a range, so `Default` is written out instead of derived.
impl Default for FieldSlider {
    fn default() -> Self {
        Self { range: vec![200.0, 800.0] }
    }
}

impl Render for FieldSlider {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let number = |value: f32| div().font_weight(FontWeight::MEDIUM).child(format!("{value}"));

        // `FieldTitle` and `FieldDescription` above the slider, which sits 8px lower (`mt-2`).
        div()
            .w(px(320.))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_sm()
                    .line_height(px(19.25))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.foreground)
                    .child("Price Range"),
            )
            .child(
                div()
                    .flex()
                    .text_sm()
                    .line_height(px(21.))
                    .text_color(theme.muted_foreground)
                    .child("Set your budget range ($")
                    .child(number(self.range[0]))
                    .child(" - ")
                    .child(number(self.range[1]))
                    .child(")."),
            )
            .child(
                div().mt_2().child(
                    Slider::new("field-slider-range", self.range[0])
                        .values(self.range.clone())
                        .max(1000.0)
                        .step(10.0)
                        .on_values_change(cx.listener(|this, values: &Vec<f32>, _, cx| {
                            this.range = values.clone();
                            cx.notify();
                        })),
                ),
            )
    }
}
