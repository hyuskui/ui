use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::calendar::CivilDate;
use crate::ui::date_picker::DatePicker;

/// Fixed so the preview looks the same every day; pass your app's real date instead.
const TODAY: CivilDate = CivilDate { year: 2026, month: 11, day: 12 };

pub struct DatePickerView {
    open: bool,
    date: Option<CivilDate>,
    month: CivilDate,
}

impl Default for DatePickerView {
    fn default() -> Self {
        Self {
            open: false,
            date: None,
            month: TODAY,
        }
    }
}

impl Render for DatePickerView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Pinned to the top of the preview so the open calendar has room below it.
        div().h(px(312.0)).child(
            DatePicker::new("due-date", self.open, self.date, self.month)
                .today(Some(TODAY))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    // Reopen on the chosen month, not wherever the user last browsed to.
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
