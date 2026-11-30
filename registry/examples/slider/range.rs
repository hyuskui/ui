//! Range
//!
//! Pass two values to `values` for a range slider. The track fills between the thumbs.
//! @order 1

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::slider::Slider;

pub struct SliderRange {
    values: Vec<f32>,
}

// Starts with a range already picked, so `Default` is written out instead of derived.
impl Default for SliderRange {
    fn default() -> Self {
        Self { values: vec![25.0, 50.0] }
    }
}

impl Render for SliderRange {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(320.0)).child(
            Slider::new("slider-range", 0.0)
                .values(self.values.clone())
                .step(5.0)
                .on_values_change(cx.listener(|this, values: &Vec<f32>, _, cx| {
                    this.values = values.clone();
                    cx.notify();
                })),
        )
    }
}
