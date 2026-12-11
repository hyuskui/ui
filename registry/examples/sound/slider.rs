//! Slider
//!
//! `SliderSound` ticks once on grab, then once per step the value crosses, pitched higher
//! toward the end of the track.
//! @order 2

use gpui::{div, prelude::*, px, Context, MouseButton, Window};

use crate::ui::slider::Slider;
use crate::ui::sound::SliderSound;

pub struct SoundSlider {
    value: f32,
    ticks: SliderSound,
}

impl Default for SoundSlider {
    fn default() -> Self {
        Self { value: 40.0, ticks: SliderSound::new() }
    }
}

impl Render for SoundSlider {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(320.0))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.ticks.grab(this.value, cx)))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, _| this.ticks.release()))
            .child(
                Slider::new("sound-slider", self.value).max(100.0).step(5.0).on_change(cx.listener(
                    |this, value: &f32, _, cx| {
                        this.value = *value;
                        this.ticks.update(*value, 0.0, 100.0, 5.0, cx);
                        cx.notify();
                    },
                )),
            )
    }
}
