//! Vertical
//!
//! `SliderOrientation::Vertical` runs the track bottom to top and fills the parent's height.
//! @order 3

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::slider::{Slider, SliderOrientation};

pub struct SliderVertical {
    levels: [f32; 2],
}

// Starts part way up, so `Default` is written out instead of derived.
impl Default for SliderVertical {
    fn default() -> Self {
        Self { levels: [50.0, 25.0] }
    }
}

impl Render for SliderVertical {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(320.0))
            .h(px(160.0))
            .flex()
            .justify_center()
            .gap_6()
            .children((0..2).map(|ix| {
                Slider::new(("slider-vertical", ix), self.levels[ix])
                    .orientation(SliderOrientation::Vertical)
                    .on_change(cx.listener(move |this, value: &f32, _, cx| {
                        this.levels[ix] = *value;
                        cx.notify();
                    }))
            }))
    }
}
