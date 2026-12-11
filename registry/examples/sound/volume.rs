//! Volume
//!
//! `set_sound_volume` and `set_sound_muted` apply to every cue in the app. `SoundToggle` is the
//! mute button.
//! @order 3

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::slider::Slider;
use crate::ui::sound::{set_sound_volume, sound_volume, Sound, SoundToggle};

#[derive(Default)]
pub struct SoundVolume;

impl Render for SoundVolume {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap(px(12.0))
            .w(px(360.0))
            .child(SoundToggle::new("sound-volume-mute"))
            .child(
                div().flex_1().child(
                    Slider::new("sound-volume", sound_volume(cx) * 100.0).max(100.0).step(1.0).on_change(
                        cx.listener(|_, value: &f32, _, cx| {
                            set_sound_volume(*value / 100.0, cx);
                            cx.notify();
                        }),
                    ),
                ),
            )
            .child(
                Button::new("sound-volume-test", "Test")
                    .variant(ButtonVariant::Outline)
                    .on_click(|_, _, cx| Sound::Notification.play(cx)),
            )
    }
}
