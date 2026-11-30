//! Inline Citation
//!
//! Sources cited right where a claim is made. The answer streams in word by word, and resting on
//! a pill shows the page it came from.
//! @height 420

use std::time::Duration;

use gpui::{div, prelude::*, px, AnyElement, App, Context, FontWeight, Task, Window};

use crate::icons::{icon, GLOBE};
use crate::theme::ActiveTheme;
use crate::ui::hover_card::HoverCard;

/// How fast the answer streams, and how long it stays up before starting over: long enough
/// for the reader to rest on a few pills.
const WORD: Duration = Duration::from_millis(55);
const HOLD: Duration = Duration::from_millis(7000);
/// Quicker than a link preview's default, since a pill exists only to be inspected.
const OPEN_DELAY: Duration = Duration::from_millis(200);

struct Citation {
    domain: &'static str,
    /// Other sources that back the same claim, counted in the pill.
    more: &'static [&'static str],
    title: &'static str,
    url: &'static str,
    snippet: &'static str,
}

const CITATIONS: [Citation; 3] = [
    Citation {
        domain: "zed.dev",
        more: &["docs.rs", "github.com"],
        title: "Animations - GPUI guide",
        url: "https://zed.dev/docs/gpui/animation",
        snippet: "with_animation re-runs a closure on every frame with the eased progress, so any \
            styled property can be animated.",
    },
    Citation {
        domain: "docs.rs",
        more: &[],
        title: "SpringAnimation in gpui",
        url: "https://docs.rs/gpui/latest/gpui/struct.SpringAnimation.html",
        snippet: "A spring keeps its velocity when the target changes, so an interrupted \
            animation turns around without a jump.",
    },
    Citation {
        domain: "github.com",
        more: &["zed.dev"],
        title: "zed-industries/zed: crates/gpui/src/elements/animation.rs",
        url: "https://github.com/zed-industries/zed/blob/main/crates/gpui",
        snippet: "Animations are driven by the window's frame clock and request a new frame \
            until they finish.",
    },
];

enum Part {
    Text(&'static str),
    Cite(usize),
}

const ANSWER: [Part; 6] = [
    Part::Text("GPUI can animate any styled element: with_animation calls your closure every frame with the eased progress."),
    Part::Cite(0),
    Part::Text("For motion that can be interrupted, such as a panel the reader toggles quickly, a spring is the better fit because it keeps its velocity."),
    Part::Cite(1),
    Part::Text("Either way the window keeps requesting frames only while something is moving, so idle views cost nothing."),
    Part::Cite(2),
];

/// An answer that streams in with its citations, holds, and streams again.
#[derive(Default)]
pub struct InlineCitationPattern {
    shown: usize,
    ticker: Option<Task<()>>,
}

impl Render for InlineCitationPattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Words and pills share one flowing row, so each word is its own wrap point.
        let total: usize = ANSWER
            .iter()
            .map(|part| match part {
                Part::Text(text) => text.split_whitespace().count(),
                Part::Cite(_) => 1,
            })
            .sum();

        if self.ticker.is_none() {
            self.ticker = Some(cx.spawn(async move |this, cx| loop {
                for _ in 0..total {
                    cx.background_executor().timer(WORD).await;
                    if this.update(cx, |this, cx| { this.shown += 1; cx.notify(); }).is_err() {
                        return;
                    }
                }
                cx.background_executor().timer(HOLD).await;
                if this.update(cx, |this, cx| { this.shown = 0; cx.notify(); }).is_err() {
                    return;
                }
            }));
        }

        let theme = cx.theme();
        let tokens: Vec<AnyElement> = ANSWER
            .iter()
            .flat_map(|part| -> Vec<AnyElement> {
                match part {
                    Part::Text(text) => text
                        .split_whitespace()
                        .map(|word| div().child(word).into_any_element())
                        .collect(),
                    Part::Cite(ix) => vec![citation(*ix, cx)],
                }
            })
            .take(self.shown)
            .collect();

        div()
            .w(px(500.0))
            .h(px(360.0))
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.muted_foreground)
                    .child("Assistant"),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x(px(4.0))
                    .gap_y(px(2.0))
                    .text_sm()
                    .text_color(theme.foreground)
                    .children(tokens),
            )
    }
}

/// A pill naming the first source and counting the rest, with the source's preview on hover.
fn citation(ix: usize, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let source = &CITATIONS[ix];
    let label = match source.more.len() {
        0 => source.domain.to_string(),
        n => format!("{} +{n}", source.domain),
    };

    let pill = div()
        .id(("pill", ix))
        .flex()
        .items_center()
        .h(px(18.0))
        .px_1p5()
        .rounded_full()
        .bg(theme.muted)
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.muted_foreground)
        .cursor_pointer()
        .hover(|this| this.bg(theme.accent).text_color(theme.foreground))
        .child(label);

    let also = (!source.more.is_empty()).then(|| {
        div()
            .pt_2()
            .border_t_1()
            .border_color(theme.border)
            .text_xs()
            .text_color(theme.muted_foreground)
            .child(format!("Also cited: {}", source.more.join(", ")))
    });

    HoverCard::new(("citation", ix))
        .width(px(300.0))
        .open_delay(OPEN_DELAY)
        .trigger(pill)
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(icon(GLOBE).size(px(12.0)).text_color(theme.muted_foreground))
                        .child(source.domain),
                )
                .child(div().font_weight(FontWeight::SEMIBOLD).child(source.title))
                .child(div().text_xs().text_color(theme.muted_foreground).truncate().child(source.url))
                .child(div().text_color(theme.muted_foreground).child(source.snippet))
                .children(also),
        )
        .into_any_element()
}
