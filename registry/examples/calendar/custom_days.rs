//! Custom Cell Size
//!
//! Larger cells with a price under each day, and a dropdown caption with full month names.
//! @order 7
//! @height 600

use gpui::{prelude::*, px, Context, SharedString, Window};

use crate::ui::calendar::{CaptionLayout, Calendar, CivilDate, DateRange, Weekday};
use crate::ui::card::Card;

/// In the current year, like shadcn's `new Date(new Date().getFullYear(), …)`.
fn from() -> CivilDate {
    CivilDate { year: CivilDate::today().year, month: 12, day: 8 }
}

pub struct CalendarCustomDays {
    month: CivilDate,
    range: DateRange,
}

impl Default for CalendarCustomDays {
    fn default() -> Self {
        Self { month: from(), range: DateRange::new(Some(from()), Some(from().add_days(10))) }
    }
}

impl Render for CalendarCustomDays {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Card::new().spacing(px(0.0)).child(
            Calendar::new("calendar-custom-days", self.month)
                .today(Some(CivilDate::today()))
                // `md:[--cell-size:--spacing(12)]`.
                .cell_size(px(48.0))
                .caption_layout(CaptionLayout::Dropdown)
                .long_month_names(true)
                .range(self.range)
                .day_note(|day| {
                    let weekend = matches!(day.weekday(), Weekday::Saturday | Weekday::Sunday);
                    Some(SharedString::from(if weekend { "$120" } else { "$100" }))
                })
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
