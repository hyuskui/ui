//! Slider
//!
//! A `Slider` in a `Field`, with the description echoing the current value.
//! @order 3

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::field::Field;
use crate::ui::slider::Slider;

pub struct FieldSlider {
    budget: f32,
}

// Starts mid-range, so `Default` is written out instead of derived.
impl Default for FieldSlider {
    fn default() -> Self {
        Self { budget: 500.0 }
    }
}

impl Render for FieldSlider {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(360.)).child(
            Field::new()
                .label("Price Range")
                .description(format!("Set your budget: up to ${}.", self.budget))
                .child(
                    Slider::new("field-slider-budget", self.budget)
                        .max(1000.0)
                        .step(10.0)
                        .on_change(cx.listener(|this, value: &f32, _, cx| {
                            this.budget = *value;
                            cx.notify();
                        })),
                ),
        )
    }
}
