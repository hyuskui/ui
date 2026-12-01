//! Choice Card
//!
//! Wrap a described switch in a bordered card that highlights when on. The switch's own
//! `on_toggle` handles clicks anywhere on the row.
//! @order 2

use gpui::{div, prelude::*, px, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::switch::Switch;

const OPTIONS: [(&str, &str); 2] = [
    ("Share across devices", "Focus is shared across devices, and turns off when you leave the app."),
    ("Enable notifications", "Receive notifications when focus mode is enabled or disabled."),
];

pub struct SwitchChoiceCard {
    on: [bool; 2],
}

// Starts with the second card on, so `Default` is written out instead of derived.
impl Default for SwitchChoiceCard {
    fn default() -> Self {
        Self { on: [false, true] }
    }
}

impl Render for SwitchChoiceCard {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (primary, border, radius) = (theme.primary, theme.border, theme.radius_lg());

        div()
            .w(px(384.))
            .flex()
            .flex_col()
            .gap(px(20.))
            .children(OPTIONS.into_iter().enumerate().map(|(ix, (label, description))| {
                let on = self.on[ix];
                div()
                    .p(px(10.))
                    .rounded(radius)
                    .border_1()
                    .border_color(if on { primary.opacity(0.3) } else { border })
                    .when(on, |this| this.bg(primary.opacity(0.05)))
                    .child(
                        Switch::new(("switch-choice-card", ix), on)
                            .label(label)
                            .description(description)
                            .on_toggle(cx.listener(move |this, on: &bool, _, cx| {
                                this.on[ix] = *on;
                                cx.notify();
                            })),
                    )
            }))
    }
}
