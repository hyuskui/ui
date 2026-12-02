//! Sheet
//!
//! A New Event sheet that opens at half height. Drag the handle up to expand it, or down to
//! dismiss; Cancel and Add close it too.
//! @order 4

use gpui::{div, prelude::*, px, Context, FontWeight, Window};

use crate::icons::{CALENDAR, CLOCK, MAP};
use crate::ios::kit::{system, text};
use crate::ios::list::{List, ListRow, ListSection};
use crate::ios::sheet::{Detent, Sheet};
use crate::ios::switch::Switch;
use crate::theme::ActiveTheme;

#[derive(Default)]
pub struct SheetDemo {
    open: bool,
    all_day: bool,
}

impl Render for SheetDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let this = cx.entity().downgrade();
        let close = move |cx: &mut gpui::App| {
            this.update(cx, |this, cx| {
                this.open = false;
                cx.notify();
            })
            .ok();
        };
        let (cancel, add, dismiss) = (close.clone(), close.clone(), close);

        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme.background)
            .child(
                div()
                    .id("new-event")
                    .h(px(50.0))
                    .px(px(20.0))
                    .rounded(px(12.0))
                    .bg(system::blue())
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .text_size(px(text::BODY))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(gpui::white())
                    .child("New Event")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open = true;
                        cx.notify();
                    })),
            )
            .child(
                Sheet::new("event-sheet", self.open)
                    .detents([Detent::Medium, Detent::Large])
                    .title("New Event")
                    .leading("Cancel", move |_, cx| cancel(cx))
                    .trailing("Add", move |_, cx| add(cx))
                    .on_dismiss(move |_, cx| dismiss(cx))
                    .child(
                        List::new()
                            .section(
                                ListSection::new()
                                    .row(ListRow::new("title", "Design review").icon(CALENDAR, system::red()))
                                    .row(ListRow::new("where", "Studio, 2nd floor").icon(MAP, system::green())),
                            )
                            .section(
                                ListSection::new()
                                    .row(ListRow::new("all-day", "All-day").trailing(
                                        Switch::new("all-day", self.all_day).on_toggle(cx.listener(
                                            |this, on: &bool, _, cx| {
                                                this.all_day = *on;
                                                cx.notify();
                                            },
                                        )),
                                    ))
                                    .row(ListRow::new("starts", "Starts").icon(CLOCK, system::orange()).value("Dec 3, 10:00"))
                                    .row(ListRow::new("ends", "Ends").value("11:00")),
                            ),
                    ),
            )
    }
}
