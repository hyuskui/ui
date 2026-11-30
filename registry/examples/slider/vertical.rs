//! Vertical
//!
//! `SliderOrientation::Vertical` runs the track bottom to top and fills the parent's height.
//! @order 3

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::slider::{Slider, SliderOrientation};

pub struct SliderVertical {
    level: f32,
    range: Vec<f32>,
}

// Starts part way up, so `Default` is written out instead of derived.
impl Default for SliderVertical {
    fn default() -> Self {
        Self {
            level: 50.0,
            range: vec![25.0, 75.0],
        }
    }
}

impl Render for SliderVertical {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .gap_12()
            .h(px(160.0))
            .child(
                Slider::new("slider-vertical", self.level)
                    .orientation(SliderOrientation::Vertical)
                    .on_change(cx.listener(|this, value: &f32, _, cx| {
                        this.level = *value;
                        cx.notify();
                    })),
            )
            .child(
                Slider::new("slider-vertical-range", 0.0)
                    .values(self.range.clone())
                    .orientation(SliderOrientation::Vertical)
                    .on_values_change(cx.listener(|this, values: &Vec<f32>, _, cx| {
                        this.range = values.clone();
                        cx.notify();
                    })),
            )
    }
}
