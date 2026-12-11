//! Controls
//!
//! Cues added to existing components: `.sound()` on any element plays on press, and handlers
//! call `Sound::play` for a state change, like a switch turning on or off.
//! @order 1

use gpui::{div, prelude::*, px, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::sound::{row_pitch, Sound, SoundExt};
use crate::ui::switch::Switch;

const ROWS: [&str; 4] = ["Profile", "Billing", "Team", "Notifications"];

pub struct SoundControls {
    selected: usize,
    alerts: bool,
}

impl Default for SoundControls {
    fn default() -> Self {
        Self { selected: 0, alerts: true }
    }
}

impl Render for SoundControls {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();

        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .w(px(280.0))
            .child(
                div().flex().flex_col().gap(px(2.0)).children(ROWS.iter().enumerate().map(|(ix, row)| {
                    // Each row a little higher than the one above.
                    div()
                        .id(ix)
                        .sound_detuned(Sound::Select, row_pitch(ix))
                        .px(px(10.0))
                        .py(px(6.0))
                        .rounded(theme.radius_md())
                        .text_sm()
                        .cursor_pointer()
                        .hover(|style| style.bg(theme.accent))
                        .when(ix == self.selected, |row| row.bg(theme.accent).text_color(theme.accent_foreground))
                        .child(*row)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.selected = ix;
                            cx.notify();
                        }))
                })),
            )
            .child(Switch::new("sound-alerts", self.alerts).label("Email alerts").on_toggle(cx.listener(
                |this, on: &bool, _, cx| {
                    this.alerts = *on;
                    if *on { Sound::ToggleOn } else { Sound::ToggleOff }.play(cx);
                    cx.notify();
                },
            )))
            .child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .child(
                        Button::new("sound-save", "Save")
                            .on_click(|_, _, cx| Sound::Success.play(cx)),
                    )
                    .child(
                        Button::new("sound-delete", "Delete")
                            .variant(ButtonVariant::Destructive)
                            .on_click(|_, _, cx| Sound::Destructive.play(cx)),
                    ),
            )
    }
}
