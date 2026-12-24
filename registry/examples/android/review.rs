//! Review Prompt
//!
//! Finish a packing list: when the last item is checked, the app asks Google Play for its review
//! card, a moment when things went well. There's no Rate button, because Play shows the card only
//! within its quota, and only to an app it installed; a button that promises a review would often
//! do nothing. A sideloaded or emulator build finishes the flow with nothing on screen.
//! @order 18

use gpui::{prelude::*, px, Context, SharedString, Window};

use crate::android::kit::{colors, symbols};
use crate::android::list::{List, ListGroup, ListItem};
use crate::android::top_app_bar::TopAppBar;
use crate::icons::icon;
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
                    Ok(()) => "The app asked Google Play for its review card".into(),
                    Err(error) => error.to_string().into(),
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
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = colors(cx);
        let mut items = ListGroup::new();
        for (ix, item) in ITEMS.iter().enumerate() {
            let packed = self.packed[ix];
            let toggle = cx.listener(move |this, _: &(), _, cx| this.toggle(ix, cx));
            let mut row = ListItem::new(("item", ix), *item).on_click(move |window, cx| toggle(&(), window, cx));
            if packed {
                row = row.trailing(icon(symbols::CHECK).size(px(24.0)).text_color(c.primary));
            }
            items = items.item(row);
        }
        let reset = cx.listener(|this, _: &(), _, cx| {
            *this = ReviewDemo::default();
            cx.notify();
        });
        let all_packed = self.packed.iter().all(|p| *p);
        TopAppBar::new("packing", "Packing list").navigation(symbols::ARROW_BACK, |_, _| {}).child(
            List::new()
                .group(items)
                .group(
                    ListGroup::new().item(
                        ListItem::new("status", if all_packed { "All packed" } else { "Check every item to finish" })
                            .supporting(self.status.clone().unwrap_or_else(|| "Finishing is when the app asks for a review".into())),
                    ),
                )
                .group(
                    ListGroup::new().item(
                        ListItem::new("reset", "Start over")
                            .supporting("Play keeps its own quota and may show nothing")
                            .on_click(move |window, cx| reset(&(), window, cx)),
                    ),
                ),
        )
    }
}
