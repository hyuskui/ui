use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::sound::{Sound, SoundToggle};

#[derive(Default)]
pub struct SoundDemo;

impl Render for SoundDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // Presses, toggles, surfaces, values, outcomes, then the named cues.
        let groups: [&[Sound]; 6] = [
            &[Sound::Tap, Sound::Select, Sound::Destructive],
            &[Sound::ToggleOn, Sound::ToggleOff],
            &[Sound::Open, Sound::Close, Sound::Swoosh],
            &[Sound::Tick, Sound::SliderTick, Sound::Key],
            &[Sound::Success, Sound::Error, Sound::Warning],
            &[Sound::Copy, Sound::Notification, Sound::Chirp, Sound::Command, Sound::Blocked],
        ];

        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(12.0))
            .w(px(560.0))
            .children(groups.into_iter().map(|sounds| {
                div().flex().flex_wrap().justify_center().gap(px(8.0)).children(sounds.iter().map(|&sound| {
                    Button::new(sound.name(), sound.name())
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_click(move |_, _, cx| sound.play(cx))
                }))
            }))
            .child(div().pt(px(4.0)).child(SoundToggle::new("sound-demo-mute")))
    }
}
