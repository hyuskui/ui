//! Review Prompt
//!
//! Finish a packing list: when the last item is checked, the app asks iOS for its rating prompt,
//! a moment when things went well. There's no Rate button, because iOS shows the prompt at most
//! three times a year and may show nothing; a button that promises a review would then do
//! nothing. Development builds show it every time, with Submit turned off.
//! @order 20

use gpui::{div, prelude::*, px, Context, SharedString, Window};

use crate::icons::{icon, CHECK};
use crate::ios::kit::{grouped_background, safe_area, system};
use crate::ios::list::{List, ListRow, ListSection};
use crate::theme::ActiveTheme;
use crate::ui::review;

const ITEMS: [&str; 4] = ["Passport", "Charger", "Headphones", "Rain jacket"];

#[derive(Default)]
pub struct ReviewDemo {
    packed: [bool; 4],
    /// Asked once per finished list, never again until it's started over.
    asked: bool,
    status: Option<SharedString>,
}

impl ReviewDemo {
    fn toggle(&mut self, ix: usize, cx: &mut Context<Self>) {
        self.packed[ix] = !self.packed[ix];
        if self.packed.iter().all(|p| *p) && !self.asked {
            self.asked = true;
            let task = review::request_review(cx);
            cx.spawn(async move |this, cx| {
                let status: SharedString = match task.await {
                    Ok(()) => "All packed. The app asked iOS for its rating prompt.".into(),
                    Err(error) => format!("All packed. {error}").into(),
                };
                this.update(cx, |this, cx| {
                    this.status = Some(status);
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
        cx.notify();
    }
}

impl Render for ReviewDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let tint = system::blue();
        let mut list = ListSection::new().footer(self.status.clone().unwrap_or_else(|| {
            "Check the last item to finish. Finishing is when the app asks for a rating.".into()
        }));
        for (ix, item) in ITEMS.iter().enumerate() {
            let packed = self.packed[ix];
            list = list.row(
                ListRow::new(("item", ix), *item)
                    .when(packed, |row| row.trailing(icon(CHECK).size(px(18.0)).text_color(tint)))
                    .on_click(cx.listener(move |this, _, _, cx| this.toggle(ix, cx))),
            );
        }
        let start_over = ListSection::new()
            .footer(
                "iOS shows the prompt at most three times in 365 days and never says whether it did. \
                 Google Play keeps its own quota. Ask after a success, not from a button.",
            )
            .row(ListRow::new("reset", "Start Over").tinted(true).on_click(cx.listener(|this, _, _, cx| {
                *this = ReviewDemo::default();
                cx.notify();
            })));

        div()
            .id("review-demo")
            .size_full()
            .overflow_y_scroll()
            .bg(grouped_background(theme))
            .text_color(theme.foreground)
            .pt(safe_area(window, cx).top)
            .child(List::new().section(list).section(start_over))
            .child(div().h(px(32.0)))
    }
}
