//! Week Numbers
//!
//! A column with each week's number.
//! @order 8

use gpui::{prelude::*, px, Context, Window};

use crate::ui::calendar::{Calendar, CivilDate};
use crate::ui::card::Card;

const TODAY: CivilDate = CivilDate { year: 2026, month: 12, day: 1 };

pub struct CalendarWeekNumbers {
    month: CivilDate,
    date: Option<CivilDate>,
}

impl Default for CalendarWeekNumbers {
    fn default() -> Self {
        let date = CivilDate { year: TODAY.year, month: 1, day: 12 };
        Self { month: date, date: Some(date) }
    }
}

impl Render for CalendarWeekNumbers {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Card::new().spacing(px(0.0)).child(
            Calendar::new("calendar-week-numbers", self.month)
                .today(Some(TODAY))
                .week_numbers(true)
                .selected(self.date)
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
