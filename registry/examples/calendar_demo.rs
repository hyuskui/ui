use gpui::{div, prelude::*, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::calendar::{CaptionLayout, Calendar, CivilDate};

/// Fixed so the preview looks the same every day; pass your app's real date instead.
const TODAY: CivilDate = CivilDate { year: 2026, month: 12, day: 1 };

pub struct CalendarDemo {
    month: CivilDate,
    date: Option<CivilDate>,
}

impl Default for CalendarDemo {
    fn default() -> Self {
        Self { month: TODAY, date: Some(TODAY) }
    }
}

impl Render for CalendarDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        // shadcn's `rounded-lg border` on the calendar.
        div().rounded(theme.radius_lg()).border_1().border_color(theme.border).bg(theme.background).child(
            Calendar::new("calendar", self.month)
                .today(Some(TODAY))
                .caption_layout(CaptionLayout::Dropdown)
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
