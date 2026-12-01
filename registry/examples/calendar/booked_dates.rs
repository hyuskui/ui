//! Booked dates
//!
//! Taken days are struck through and can't be picked.
//! @order 6

use gpui::{prelude::*, px, Context, Window};

use crate::ui::calendar::{Calendar, CivilDate};
use crate::ui::card::Card;

const TODAY: CivilDate = CivilDate { year: 2026, month: 12, day: 1 };

pub struct CalendarBookedDates {
    month: CivilDate,
    date: Option<CivilDate>,
}

impl Default for CalendarBookedDates {
    fn default() -> Self {
        let date = CivilDate { year: TODAY.year, month: 1, day: 6 };
        Self { month: date, date: Some(date) }
    }
}

impl Render for CalendarBookedDates {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // January 12 to 26 are booked.
        let booked = |day: CivilDate| day.year == TODAY.year && day.month == 1 && (12..=26).contains(&day.day);
        Card::new().spacing(px(0.0)).child(
            Calendar::new("calendar-booked", self.month)
                .today(Some(TODAY))
                .booked(booked)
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
