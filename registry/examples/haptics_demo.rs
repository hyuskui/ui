use gpui::{div, AnyElement, prelude::*, px, relative, Context, Hsla, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::haptics::{self, Feedback, Impact, Notification};
use crate::ui::switch::Switch;

/// One kind of feedback: what to call, when to use it, and its taps as (strength 0 to 1, sharp).
struct Kind {
    name: &'static str,
    call: &'static str,
    when: &'static str,
    feedback: Feedback,
    taps: &'static [(f32, bool)],
}

static GROUPS: [&[Kind]; 3] = [
    &[
        Kind { name: "Light", call: "impact(Impact::Light)", when: "A small piece clicks into place", feedback: Feedback::Impact(Impact::Light), taps: &[(0.35, false)] },
        Kind { name: "Medium", call: "impact(Impact::Medium)", when: "A card snaps to a slot", feedback: Feedback::Impact(Impact::Medium), taps: &[(0.6, false)] },
        Kind { name: "Heavy", call: "impact(Impact::Heavy)", when: "Something large lands", feedback: Feedback::Impact(Impact::Heavy), taps: &[(1.0, false)] },
        Kind { name: "Soft", call: "impact(Impact::Soft)", when: "A cushioned, spread-out bump", feedback: Feedback::Impact(Impact::Soft), taps: &[(0.5, false)] },
        Kind { name: "Rigid", call: "impact(Impact::Rigid)", when: "A short, hard knock", feedback: Feedback::Impact(Impact::Rigid), taps: &[(0.8, true)] },
        Kind { name: "Selection", call: "selection()", when: "A picker, segment or stepper moved a step", feedback: Feedback::Selection, taps: &[(0.2, true)] },
    ],
    &[
        Kind { name: "Success", call: "Notification::Success", when: "A task finished, such as a payment", feedback: Feedback::Notification(Notification::Success), taps: &[(0.45, true), (0.9, true)] },
        Kind { name: "Warning", call: "Notification::Warning", when: "Something needs attention", feedback: Feedback::Notification(Notification::Warning), taps: &[(0.9, true), (0.45, true)] },
        Kind { name: "Error", call: "Notification::Error", when: "A task failed", feedback: Feedback::Notification(Notification::Error), taps: &[(0.7, true), (0.7, true), (0.9, true), (0.45, true)] },
    ],
    &[
        Kind { name: "Toggle on", call: "toggle(true)", when: "A switch turned on", feedback: Feedback::Toggle(true), taps: &[(0.5, true)] },
        Kind { name: "Toggle off", call: "toggle(false)", when: "A switch turned off", feedback: Feedback::Toggle(false), taps: &[(0.35, true)] },
        Kind { name: "Threshold", call: "threshold(true)", when: "A drag passed the point where letting go acts", feedback: Feedback::Threshold(true), taps: &[(0.7, false)] },
        Kind { name: "Back out", call: "threshold(false)", when: "The drag backed out of it", feedback: Feedback::Threshold(false), taps: &[(0.35, false)] },
    ],
];

#[derive(Default)]
pub struct HapticsDemo {
    played: Option<&'static str>,
}

impl HapticsDemo {
    fn tile(&self, kind: &'static Kind, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let played = self.played == Some(kind.name);
        let bar: Hsla = if played { theme.primary } else { theme.muted_foreground.opacity(0.55) };
        let (radius, border, card, accent, muted) = (
            theme.radius,
            if played { theme.primary } else { theme.border },
            theme.card,
            theme.accent,
            theme.muted_foreground,
        );

        // The taps, left to right: taller is stronger, narrower is sharper.
        let pattern = div().h(px(32.0)).flex().items_end().gap(px(5.0)).children(kind.taps.iter().map(|&(strength, sharp)| {
            div()
                .w(px(if sharp { 4.0 } else { 9.0 }))
                .h(relative(strength))
                .rounded_full()
                .bg(bar)
        }));

        div()
            .id(SharedString::from(kind.name))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .p(px(12.0))
            .rounded(radius)
            .border_1()
            .border_color(border)
            .bg(card)
            .cursor_pointer()
            .hover(move |s| s.bg(accent))
            .child(pattern)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(div().text_sm().font_weight(gpui::FontWeight::MEDIUM).child(kind.name))
                    .child(div().text_xs().text_color(muted).child(kind.when))
                    .child(div().pt(px(4.0)).text_xs().font_family("Geist Mono").text_color(muted).child(kind.call)),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                haptics::play(kind.feedback, cx);
                // Off, nothing plays, so nothing lights up.
                this.played = haptics::enabled(cx).then_some(kind.name);
                cx.notify();
            }))
            .into_any_element()
    }
}

impl Render for HapticsDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let groups: Vec<_> = GROUPS
            .iter()
            .map(|kinds| {
                let tiles: Vec<_> = kinds.iter().map(|kind| self.tile(kind, cx)).collect();
                // Switches and drags come in pairs: one row of four.
                let columns = if kinds.len() == 4 { 4 } else { 3 };
                div().grid().grid_cols(columns).gap(px(8.0)).children(tiles)
            })
            .collect();
        let muted = cx.theme().muted_foreground;
        let enabled = haptics::enabled(cx);

        div()
            .w(px(600.0))
            .flex()
            .flex_col()
            .gap(px(16.0))
            .text_color(cx.theme().foreground)
            .child(div().flex().flex_col().gap(px(16.0)).when(!enabled, |grid| grid.opacity(0.5)).children(groups))
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(16.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .text_color(muted)
                            .child("This preview has no haptics backend, so a tap only lights up. In an app the iOS or Android backend plays it."),
                    )
                    .child(
                        Switch::new("haptics-enabled", haptics::enabled(cx))
                            .label("Haptics")
                            .on_toggle(cx.listener(|this, on: &bool, _, cx| {
                                haptics::set_enabled(*on, cx);
                                this.played = None;
                                cx.notify();
                            })),
                    ),
            )
    }
}
