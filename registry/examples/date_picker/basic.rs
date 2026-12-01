//! Basic
//!
//! A labelled button that opens a calendar.
//! @order 1

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::calendar::CivilDate;
use crate::ui::date_picker::{DatePicker, DatePickerIcon};
use crate::ui::field::Field;

const TODAY: CivilDate = CivilDate { year: 2026, month: 12, day: 1 };

pub struct DatePickerBasic {
    open: bool,
    date: Option<CivilDate>,
    month: CivilDate,
}

impl Default for DatePickerBasic {
    fn default() -> Self {
        Self { open: false, date: None, month: TODAY }
    }
}

impl Render for DatePickerBasic {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(176.0)).child(
            Field::new().label("Date").child(
                DatePicker::new("date-picker-basic", self.open, self.date, self.month)
                    .today(Some(TODAY))
                    .muted_placeholder(false)
                        .icon(DatePickerIcon::None)
                    .width(px(176.0))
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
            ),
        )
    }
}
