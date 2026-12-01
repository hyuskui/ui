//! Range Calendar
//!
//! Two months side by side for picking a range of dates.
//! @order 2

use gpui::{div, prelude::*, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::calendar::{Calendar, CivilDate, DateRange};

const TODAY: CivilDate = CivilDate { year: 2026, month: 12, day: 1 };
const FROM: CivilDate = CivilDate { year: 2026, month: 1, day: 12 };

pub struct CalendarRange {
    month: CivilDate,
    range: DateRange,
}

impl Default for CalendarRange {
    fn default() -> Self {
        Self { month: FROM, range: DateRange::new(Some(FROM), Some(FROM.add_days(30))) }
    }
}

impl Render for CalendarRange {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div().rounded(theme.radius_lg()).border_1().border_color(theme.border).bg(theme.background).child(
            Calendar::new("calendar-range", self.month)
                .today(Some(TODAY))
                .months(2)
                .range(self.range)
                .on_range_change(cx.listener(|this, range: &DateRange, _, cx| {
                    this.range = *range;
                    cx.notify();
                }))
                .on_month_change(cx.listener(|this, month: &CivilDate, _, cx| {
                    this.month = *month;
                    cx.notify();
                })),
        )
    }
}
