use gpui::{div, prelude::*, px, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::slider::Slider;

pub struct VolumeSettings {
    volume: f32,
}

// Starts at half volume, so `Default` is written out instead of derived.
impl Default for VolumeSettings {
    fn default() -> Self {
        Self { volume: 50.0 }
    }
}

impl Render for VolumeSettings {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .flex()
            .flex_col()
            .gap_3()
            .w(px(320.0))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .text_sm()
                    .child("Volume")
                    .child(
                        div()
                            .text_color(theme.muted_foreground)
                            .child(format!("{}%", self.volume)),
                    ),
            )
            .child(
                Slider::new("volume", self.volume)
                    .max(100.0)
                    .step(5.0)
                    .on_change(cx.listener(|this, value: &f32, _, cx| {
                        this.volume = *value;
                        cx.notify();
                    })),
            )
    }
}
