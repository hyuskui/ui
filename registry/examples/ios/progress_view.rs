//! Progress View
//!
//! Downloads at different stages, with a label and percentage; tap Simulate to advance them.
//! @order 14

use gpui::{div, prelude::*, px, Context, Window};

use crate::ios::button::{Button, ButtonStyle};
use crate::ios::kit::{grouped_background, safe_area, system};
use crate::ios::list::{List, ListSection};
use crate::ios::progress_view::ProgressView;
use crate::theme::ActiveTheme;

pub struct Downloads {
    progress: [f32; 3],
}

impl Default for Downloads {
    fn default() -> Self {
        Self { progress: [0.25, 0.6, 1.0] }
    }
}

impl Render for Downloads {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let safe = safe_area(window, cx);
        let row = |view| div().w_full().px(px(16.0)).py(px(12.0)).child(view);
        let [a, b, c] = self.progress;
        div()
            .size_full()
            .bg(grouped_background(theme))
            .text_color(theme.foreground)
            .pt(safe.top)
            .child(
                List::new()
                    .section(
                        ListSection::new()
                            .header("Downloads")
                            .child(row(ProgressView::new(a).label("Podcast episode").show_percent(true)))
                            .child(row(ProgressView::new(b).label("Offline maps").show_percent(true)))
                            .child(row(
                                ProgressView::new(c).label("Photos backup").show_percent(true).tint(system::green()),
                            )),
                    )
                    .section(ListSection::new().child(div().w_full().p(px(8.0)).child(
                        Button::new("simulate", "Simulate Progress").style(ButtonStyle::Plain).full_width(true).on_click(
                            cx.listener(|this, _, _, cx| {
                                for value in &mut this.progress {
                                    *value = if *value >= 1.0 { 0.0 } else { (*value + 0.15).min(1.0) };
                                }
                                cx.notify();
                            }),
                        ),
                    ))),
            )
    }
}
