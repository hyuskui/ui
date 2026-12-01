use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::slider::Slider;

pub struct VolumeSettings {
    volume: f32,
}

// Starts at 75, so `Default` is written out instead of derived.
impl Default for VolumeSettings {
    fn default() -> Self {
        Self { volume: 75.0 }
    }
}

impl Render for VolumeSettings {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(320.0)).child(
            Slider::new("volume", self.volume)
                .max(100.0)
                .step(1.0)
                .on_change(cx.listener(|this, value: &f32, _, cx| {
                    this.volume = *value;
                    cx.notify();
                })),
        )
    }
}
