use gpui::{div, prelude::*, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::calendar::{Calendar, CivilDate, DateRange};

/// Fixed so the preview looks the same every day; pass your app's real date instead.
const TODAY: CivilDate = CivilDate { year: 2026, month: 11, day: 12 };

pub struct CalendarView {
    month: CivilDate,
    date: Option<CivilDate>,
    range_month: CivilDate,
    range: DateRange,
}

impl Default for CalendarView {
    fn default() -> Self {
        Self {
            month: TODAY,
            date: Some(TODAY),
            range_month: TODAY,
            range: DateRange::new(Some(TODAY.add_days(4)), Some(TODAY.add_days(10))),
        }
    }
}

impl Render for CalendarView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let frame = || {
            div()
                .rounded(theme.radius)
                .border_1()
                .border_color(theme.border)
                .bg(theme.background)
                .shadow_sm()
        };

        div()
            .flex()
            .items_start()
            .gap_6()
            .child(
                frame().child(
                    Calendar::new("calendar", self.month)
                        .today(Some(TODAY))
                        .selected(self.date)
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
            .child(
                frame().child(
                    Calendar::new("range-calendar", self.range_month)
                        .today(Some(TODAY))
                        .range(self.range)
                        .on_range_change(cx.listener(|this, range: &DateRange, _, cx| {
                            this.range = *range;
                            cx.notify();
                        }))
                        .on_month_change(cx.listener(|this, month: &CivilDate, _, cx| {
                            this.range_month = *month;
                            cx.notify();
                        })),
                ),
            )
    }
}
