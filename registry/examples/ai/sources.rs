//! Sources
//!
//! The pages the agent read to write a reply. The count climbs while it searches, then the
//! trigger opens into a list of links the reader can check.
//! @height 380

use std::time::Duration;

use gpui::{div, prelude::*, px, Context, FontWeight, Task, Window};

use crate::icons::{icon, CHEVRON_DOWN, CHEVRON_RIGHT, GLOBE};
use crate::theme::ActiveTheme;
use crate::ui::collapsible::Collapsible;
use crate::ui::marker::Marker;
use crate::ui::spinner::Spinner;

/// How often another source comes in, and how long the finished reply stays up.
const FOUND: Duration = Duration::from_millis(700);
const HOLD: Duration = Duration::from_millis(4500);

const SOURCES: [(&str, &str); 4] = [
    ("Animations - GPUI guide", "zed.dev"),
    ("gpui::AnimationExt", "docs.rs"),
    ("zed-industries/zed: crates/gpui", "github.com"),
    ("Spring physics for UI motion", "joshwcomeau.com"),
];

const ANSWER: &str = "GPUI animates any styled element with with_animation, which re-runs a \
    closure every frame with the eased progress. For motion that can be interrupted, a spring \
    keeps the velocity when its target changes.";

/// A search that collects four sources, answers, and starts over.
#[derive(Default)]
pub struct SourcesPattern {
    found: usize,
    /// The reader's choice; `None` follows the search, open once it is done.
    open: Option<bool>,
    ticker: Option<Task<()>>,
}

impl Render for SourcesPattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.ticker.is_none() {
            self.ticker = Some(cx.spawn(async move |this, cx| loop {
                for _ in 0..SOURCES.len() {
                    cx.background_executor().timer(FOUND).await;
                    if this.update(cx, |this, cx| { this.found += 1; cx.notify(); }).is_err() {
                        return;
                    }
                }
                cx.background_executor().timer(HOLD).await;
                if this
                    .update(cx, |this, cx| { this.found = 0; this.open = None; cx.notify(); })
                    .is_err()
                {
                    return;
                }
            }));
        }

        let theme = cx.theme();
        let done = self.found == SOURCES.len();
        let open = self.open.unwrap_or(done);

        let trigger = if done {
            div()
                .id("sources-trigger")
                .flex()
                .items_center()
                .gap_1()
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.muted_foreground)
                .hover(|this| this.text_color(theme.foreground))
                .child(format!("Used {} sources", SOURCES.len()))
                .child(
                    icon(if open { CHEVRON_DOWN } else { CHEVRON_RIGHT })
                        .size(px(14.0))
                        .text_color(theme.muted_foreground),
                )
                .into_any_element()
        } else {
            Marker::new("searching")
                .icon(Spinner::new().color(theme.muted_foreground))
                .shimmer(true)
                .child(match self.found {
                    0 => "Searching the web".to_string(),
                    1 => "Found 1 source".to_string(),
                    n => format!("Found {n} sources"),
                })
                .into_any_element()
        };

        // Rows stay in the list as they arrive, so opening early shows what has come in so far.
        let rows = SOURCES.iter().take(self.found).enumerate().map(|(ix, (title, domain))| {
            div()
                .id(("source", ix))
                .flex()
                .items_center()
                .gap_3()
                .px_2()
                .py_1p5()
                .rounded_md()
                .cursor_pointer()
                .hover(|this| this.bg(theme.accent))
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .size(px(24.0))
                        .rounded_md()
                        .border_1()
                        .border_color(theme.border)
                        .bg(theme.muted)
                        .child(icon(GLOBE).size(px(12.0)).text_color(theme.muted_foreground)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .child(div().text_sm().text_color(theme.foreground).truncate().child(*title))
                        .child(div().text_xs().text_color(theme.muted_foreground).child(*domain)),
                )
        });

        div()
            .w(px(460.0))
            .h(px(320.0))
            .flex()
            .flex_col()
            .gap_3()
            .child(
                Collapsible::new("sources", open)
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.open = Some(*open);
                        cx.notify();
                    }))
                    .trigger(trigger)
                    .content(div().flex().flex_col().gap_0p5().pt_2().children(rows)),
            )
            .when(done, |this| {
                this.child(div().text_sm().text_color(theme.foreground).child(ANSWER))
            })
    }
}
