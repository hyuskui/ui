//! Range Picker
//!
//! Two months side by side for picking a range; the button shows both ends.
//! @order 2

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::calendar::{CivilDate, DateRange};
use crate::ui::date_picker::{format_short, DatePicker};
use crate::ui::field::Field;

/// In the current year, like shadcn's `new Date(new Date().getFullYear(), …)`.
fn from() -> CivilDate {
    CivilDate { year: CivilDate::today().year, month: 1, day: 20 }
}

pub struct DatePickerRange {
    open: bool,
    range: DateRange,
    month: CivilDate,
}

impl Default for DatePickerRange {
    fn default() -> Self {
        Self { open: false, range: DateRange::new(Some(from()), Some(from().add_days(20))), month: from() }
    }
}

impl Render for DatePickerRange {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(240.0)).child(
            Field::new().label("Date Picker Range").child(
                DatePicker::new("date-picker-range", self.open, None, self.month)
                    .today(Some(CivilDate::today()))
                    .width(px(240.0))
                    .format(format_short)
                    .months(2)
                    .range(self.range)
                    .on_range_change(cx.listener(|this, range: &DateRange, _, cx| {
                        this.range = *range;
                        cx.notify();
                    }))
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.open = *open;
                        if let Some(start) = this.range.start.filter(|_| *open) {
                            this.month = start;
                        }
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
