use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::calendar::CivilDate;
use crate::ui::date_picker::{DatePicker, DatePickerIcon};

/// Fixed so the preview looks the same every day; pass your app's real date instead.

pub struct DatePickerDemo {
    open: bool,
    date: Option<CivilDate>,
    month: CivilDate,
}

impl Default for DatePickerDemo {
    fn default() -> Self {
        Self { open: false, date: None, month: CivilDate::today() }
    }
}

impl Render for DatePickerDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(212.0)).child(
            DatePicker::new("date-picker-demo", self.open, self.date, self.month)
                .today(Some(CivilDate::today()))
                .icon(DatePickerIcon::Chevron)
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    // `defaultMonth={date}`: reopen on the chosen month.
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
        )
    }
}
