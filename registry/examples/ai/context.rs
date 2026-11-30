//! Context
//!
//! How much of the model's context window the conversation uses. A ring in the composer fills as
//! the chat grows; resting on it breaks the usage down by kind and estimates the cost.
//! @height 440

use std::f32::consts::TAU;
use std::time::Duration;

use gpui::{
    canvas, div, point, prelude::*, px, Context, FontWeight, Hsla, PathBuilder, PathStyle,
    StrokeOptions, Task, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::hover_card::HoverCard;
use crate::ui::popover::{Align, Side};
use crate::ui::progress::Progress;
use crate::ui::separator::Separator;

const MAX_TOKENS: f32 = 200_000.0;
/// Each tick is one more turn of the conversation.
const TICK: Duration = Duration::from_millis(450);
const HOLD: Duration = Duration::from_millis(4000);
const START: f32 = 8_400.0;
const TURNS: [f32; 12] = [
    6_200.0, 11_800.0, 4_300.0, 17_500.0, 9_100.0, 22_600.0, 7_400.0, 14_900.0, 26_300.0, 8_800.0,
    19_700.0, 12_400.0,
];
/// Past this share the ring turns red, so the reader knows to start a new chat.
const WARN_AT: f32 = 0.8;

/// How the used tokens split, with each kind's price in dollars per million tokens.
const BREAKDOWN: [(&str, f32, f32); 4] = [
    ("Input", 0.58, 3.0),
    ("Output", 0.17, 15.0),
    ("Reasoning", 0.11, 15.0),
    ("Cache read", 0.14, 0.3),
];

/// A conversation whose context fills up turn by turn, then clears.
#[derive(Default)]
pub struct ContextPattern {
    turns: usize,
    ticker: Option<Task<()>>,
}

impl Render for ContextPattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.ticker.is_none() {
            self.ticker = Some(cx.spawn(async move |this, cx| loop {
                for _ in 0..TURNS.len() {
                    cx.background_executor().timer(TICK).await;
                    if this.update(cx, |this, cx| { this.turns += 1; cx.notify(); }).is_err() {
                        return;
                    }
                }
                cx.background_executor().timer(HOLD).await;
                if this.update(cx, |this, cx| { this.turns = 0; cx.notify(); }).is_err() {
                    return;
                }
            }));
        }

        let theme = cx.theme();
        let used = START + TURNS.iter().take(self.turns).sum::<f32>();
        let share = used / MAX_TOKENS;
        let ring_color = if share >= WARN_AT { theme.destructive } else { theme.primary };
        let cost: f32 = BREAKDOWN.iter().map(|(_, part, price)| used * part * price / 1e6).sum();

        let trigger = div()
            .id("context-trigger")
            .flex()
            .items_center()
            .gap_1p5()
            .h(px(28.0))
            .px_2()
            .rounded_md()
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.muted_foreground)
            .cursor_pointer()
            .hover(|this| this.bg(theme.accent).text_color(theme.foreground))
            .child(ring(share, ring_color, theme.border))
            .child(format!("{:.0}%", share * 100.0));

        let row = |label: &'static str, value: String| {
            div()
                .flex()
                .justify_between()
                .text_xs()
                .child(div().text_color(theme.muted_foreground).child(label))
                .child(div().font_family("Geist Mono").child(value))
        };

        let card = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_baseline()
                    .child(div().font_weight(FontWeight::MEDIUM).child("Context window"))
                    .child(
                        div()
                            .text_xs()
                            .font_family("Geist Mono")
                            .text_color(theme.muted_foreground)
                            .child(format!("{} / {}", tokens(used), tokens(MAX_TOKENS))),
                    ),
            )
            .child(Progress::new(share * 100.0).id("context-usage"))
            .child(
                div().flex().flex_col().gap_1p5().children(
                    BREAKDOWN.iter().map(|(label, part, _)| row(label, tokens(used * part))),
                ),
            )
            .child(Separator::horizontal())
            .child(row("Estimated cost", format!("${cost:.2}")));

        // The ring lives in the composer's toolbar, where the reader looks while typing.
        let composer = div()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded_lg()
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .child(
                div()
                    .h(px(44.0))
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child("Ask a follow-up..."),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(format!("Turn {}", self.turns + 1)),
                    )
                    .child(
                        HoverCard::new("context")
                            .width(px(280.0))
                            .side(Side::Top)
                            .align(Align::End)
                            .open_delay(Duration::from_millis(150))
                            .trigger(trigger)
                            .child(card),
                    ),
            );

        div()
            .w(px(460.0))
            .h(px(380.0))
            .flex()
            .flex_col()
            .justify_end()
            .child(composer)
    }
}

/// Token counts as people say them: 8.4K, 200K.
fn tokens(count: f32) -> String {
    if count >= 1_000.0 {
        let k = count / 1_000.0;
        if k.fract() < 0.05 { format!("{k:.0}K") } else { format!("{k:.1}K") }
    } else {
        format!("{count:.0}")
    }
}

/// A 14px ring filled clockwise from 12 o'clock. GPUI has no circular progress, so it is
/// painted on a canvas: a full track, then an arc over it.
fn ring(share: f32, color: Hsla, track: Hsla) -> impl IntoElement {
    const SIZE: f32 = 14.0;
    const STROKE: f32 = 2.0;
    let share = share.clamp(0.0, 1.0);
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let (cx, cy) = (f32::from(bounds.center().x), f32::from(bounds.center().y));
            let r = (SIZE - STROKE) / 2.0;
            let stroke = || {
                PathBuilder::fill().with_style(PathStyle::Stroke(StrokeOptions {
                    line_width: STROKE,
                    ..Default::default()
                }))
            };
            let at = |turn: f32| point(px(cx + r * (turn * TAU).sin()), px(cy - r * (turn * TAU).cos()));

            let mut circle = stroke();
            circle.move_to(at(0.0));
            circle.arc_to(point(px(r), px(r)), px(0.0), false, true, at(0.5));
            circle.arc_to(point(px(r), px(r)), px(0.0), false, true, at(0.0));
            if let Ok(path) = circle.build() {
                window.paint_path(path, track);
            }

            if share > 0.0 {
                let mut arc = stroke();
                arc.move_to(at(0.0));
                // An arc can't end where it starts, so a full ring is drawn as two halves.
                if share >= 0.999 {
                    arc.arc_to(point(px(r), px(r)), px(0.0), false, true, at(0.5));
                    arc.arc_to(point(px(r), px(r)), px(0.0), false, true, at(0.0));
                } else {
                    arc.arc_to(point(px(r), px(r)), px(0.0), share > 0.5, true, at(share));
                }
                if let Ok(path) = arc.build() {
                    window.paint_path(path, color);
                }
            }
        },
    )
    .flex_none()
    .size(px(SIZE))
}
