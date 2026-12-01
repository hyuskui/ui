//! Basic
//!
//! A single-date calendar.
//! @order 1

use gpui::{div, prelude::*, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::calendar::{Calendar, CivilDate};

const TODAY: CivilDate = CivilDate { year: 2026, month: 12, day: 1 };

pub struct CalendarBasic {
    month: CivilDate,
    date: Option<CivilDate>,
}

impl Default for CalendarBasic {
    fn default() -> Self {
        Self { month: TODAY, date: None }
    }
}

impl Render for CalendarBasic {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div().rounded(theme.radius_lg()).border_1().border_color(theme.border).bg(theme.background).child(
            Calendar::new("calendar-basic", self.month)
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
        )
    }
}
