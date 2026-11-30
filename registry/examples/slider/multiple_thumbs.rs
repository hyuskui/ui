//! Multiple Thumbs
//!
//! `values` takes any number of thumbs. Clicking the track moves the nearest one, and no thumb
//! can pass its neighbours.
//! @order 2

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::slider::Slider;

pub struct SliderMultipleThumbs {
    values: Vec<f32>,
}

// Starts with three thumbs spread out, so `Default` is written out instead of derived.
impl Default for SliderMultipleThumbs {
    fn default() -> Self {
        Self { values: vec![10.0, 20.0, 70.0] }
    }
}

impl Render for SliderMultipleThumbs {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(320.0)).child(
            Slider::new("slider-multiple", 0.0)
                .values(self.values.clone())
                .step(10.0)
                .on_values_change(cx.listener(|this, values: &Vec<f32>, _, cx| {
                    this.values = values.clone();
                    cx.notify();
                })),
        )
    }
}
