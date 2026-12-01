//! Time Picker
//!
//! A date picker beside a time field.
//! @order 5

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::calendar::{CaptionLayout, CivilDate};
use crate::ui::date_picker::{DatePicker, DatePickerIcon};
use crate::ui::field::Field;
use crate::ui::input::TextInput;

const TODAY: CivilDate = CivilDate { year: 2026, month: 12, day: 1 };

pub struct DatePickerTime {
    open: bool,
    date: Option<CivilDate>,
    month: CivilDate,
}

impl Default for DatePickerTime {
    fn default() -> Self {
        Self { open: false, date: None, month: TODAY }
    }
}

impl Render for DatePickerTime {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let time = window.use_keyed_state("time-picker", cx, |_, cx| TextInput::new(cx).default_value("10:30:00 AM"));
        // `FieldGroup className="max-w-xs flex-row"`: the date field takes what the time field
        // leaves.
        div()
            .w(px(320.0))
            .flex()
            .gap_4()
            .child(
                div().flex_1().child(Field::new().label("Date").child(
                    DatePicker::new("date-picker-time", self.open, self.date, self.month)
                        .today(Some(TODAY))
                        .muted_placeholder(false)
                        .icon(DatePickerIcon::Chevron)
                        .placeholder("Select date")
                        .width(px(128.0))
                        .caption_layout(CaptionLayout::Dropdown)
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.open = *open;
                            if let Some(date) = this.date.filter(|_| *open) {
                                this.month = date;
                            }
                            cx.notify();
                        }))
                        .on_select(cx.listener(|this, date: &CivilDate, _, cx| {
                            this.date = Some(*date);
                            cx.notify();
                        }))
                        .on_month_change(cx.listener(|this, month: &CivilDate, _, cx| {
                            this.month = *month;
                            cx.notify();
                        })),
                )),
            )
            .child(div().w(px(128.0)).child(Field::new().label("Time").child(time)))
    }
}
