//! Time Picker
//!
//! Pick when an alarm rings: drag the hand around the dial, or tap an hour, then the minutes.
//! Tap an alarm to change it.
//! @order 9

use gpui::{div, prelude::*, Context, Window};

use crate::android::kit::symbols;
use crate::android::list::{List, ListGroup, ListItem};
use crate::android::switch::Switch;
use crate::android::time_picker::{format_time, TimePicker};
use crate::android::top_app_bar::{page_background, TopAppBar};

const LABELS: [&str; 4] = ["Weekdays", "Weekends", "Gym", "Medicine"];

pub struct Alarms {
    times: [(u8, u8); 4],
    on: [bool; 4],
    editing: Option<usize>,
    twenty_four_hour: bool,
}

impl Default for Alarms {
    fn default() -> Self {
        Self { times: [(7, 0), (9, 30), (18, 15), (21, 0)], on: [true, false, true, true], editing: Some(0), twenty_four_hour: false }
    }
}

impl Render for Alarms {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let h24 = self.twenty_four_hour;
        let mut alarms = ListGroup::new();
        for ix in 0..LABELS.len() {
            let (hour, minute) = self.times[ix];
            let edit = cx.listener(move |this, _: &(), _, cx| {
                this.editing = Some(ix);
                cx.notify();
            });
            alarms = alarms.item(
                ListItem::new(("alarm", ix), format_time(hour, minute, h24))
                    .supporting(LABELS[ix])
                    .trailing(Switch::new(("alarm-switch", ix), self.on[ix]).on_toggle(cx.listener(
                        move |this, on: &bool, _, cx| {
                            this.on[ix] = *on;
                            cx.notify();
                        },
                    )))
                    .on_click(move |w, cx| edit(&(), w, cx)),
            );
        }
        let toggle_format = std::rc::Rc::new(cx.listener(|this, _: &(), _, cx| {
            this.twenty_four_hour = !this.twenty_four_hour;
            cx.notify();
        }));
        let settings = ListGroup::new().item(
            ListItem::new("format", "Use 24-hour time")
                .trailing(Switch::new("format-switch", h24).on_toggle({
                    let toggle = toggle_format.clone();
                    move |_: &bool, w, cx| toggle(&(), w, cx)
                }))
                .on_click(move |w, cx| toggle_format(&(), w, cx)),
        );
        let close = cx.listener(|this, _: &(), _, cx| {
            this.editing = None;
            cx.notify();
        });
        let (hour, minute) = self.editing.map_or((7, 0), |ix| self.times[ix]);

        div()
            .size_full()
            .bg(page_background(cx))
            .child(
                TopAppBar::new("alarms", "Alarms")
                    .navigation(symbols::ARROW_BACK, |_, _| {})
                    .child(List::new().group(alarms).group(settings)),
            )
            .child(
                TimePicker::new("alarm-time", self.editing.is_some())
                    .time(hour, minute)
                    .twenty_four_hour(h24)
                    .on_confirm(cx.listener(|this, time: &(u8, u8), _, cx| {
                        if let Some(ix) = this.editing.take() {
                            this.times[ix] = *time;
                            this.on[ix] = true;
                        }
                        cx.notify();
                    }))
                    .on_dismiss(move |w, cx| close(&(), w, cx)),
            )
    }
}
