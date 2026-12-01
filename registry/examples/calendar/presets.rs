//! Presets
//!
//! Buttons under the calendar that jump to a date relative to today.
//! @order 4
//! @height 520

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::calendar::{Calendar, CivilDate};
use crate::ui::card::{Card, CardSize};

const PRESETS: [(&str, i64); 5] =
    [("Today", 0), ("Tomorrow", 1), ("In 3 days", 3), ("In a week", 7), ("In 2 weeks", 14)];

pub struct CalendarPresets {
    month: CivilDate,
    date: Option<CivilDate>,
}

impl Default for CalendarPresets {
    fn default() -> Self {
        Self { month: CivilDate::today(), date: Some(CivilDate { year: CivilDate::today().year, month: 2, day: 12 }) }
    }
}

impl Render for CalendarPresets {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let presets = div().flex().flex_wrap().gap_2().children(PRESETS.iter().enumerate().map(|(ix, (label, days))| {
            let days = *days;
            // `flex-1`: each button grows to share its row.
            div().flex_1().child(
                Button::new(("preset", ix), *label)
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .full_width()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let date = CivilDate::today().add_days(days);
                        this.date = Some(date);
                        this.month = date.first_of_month();
                        cx.notify();
                    })),
            )
        }));

        div().max_w(px(300.0)).child(
            Card::new()
                .size(CardSize::Sm)
                .footer(presets)
                .child(
                    // `[--cell-size:--spacing(9.5)]`, flush to the card's content edges.
                    Calendar::new("calendar-presets", self.month)
                        .today(Some(CivilDate::today()))
                        .cell_size(px(38.0))
                        .padding(px(0.0))
                        .fixed_weeks(true)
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
    }
}
