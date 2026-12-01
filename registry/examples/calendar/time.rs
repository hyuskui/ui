//! Date and Time Picker
//!
//! A calendar with start and end time fields under it.
//! @order 5
//! @height 560

use gpui::{div, prelude::*, Context, Window};

use crate::icons::{icon, CLOCK_2};
use crate::theme::ActiveTheme;
use crate::ui::calendar::{Calendar, CivilDate};
use crate::ui::card::{Card, CardSize};
use crate::ui::field::Field;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;

const TODAY: CivilDate = CivilDate { year: 2026, month: 12, day: 1 };

pub struct CalendarTime {
    month: CivilDate,
    date: Option<CivilDate>,
}

impl Default for CalendarTime {
    fn default() -> Self {
        Self { month: TODAY, date: Some(CivilDate { day: 12, ..TODAY }) }
    }
}

impl Render for CalendarTime {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let from = window.use_keyed_state("time-from", cx, |_, cx| TextInput::new(cx).default_value("10:30:00 AM"));
        let to = window.use_keyed_state("time-to", cx, |_, cx| TextInput::new(cx).default_value("12:30:00 PM"));
        let clock = move || icon(CLOCK_2).text_color(muted);

        let fields = div()
            .flex()
            .flex_col()
            .gap_5()
            .w_full()
            .child(Field::new().label("Start Time").child(InputGroup::new(from).leading(clock())))
            .child(Field::new().label("End Time").child(InputGroup::new(to).leading(clock())));

        Card::new().size(CardSize::Sm).footer(fields).child(
            Calendar::new("calendar-time", self.month)
                .today(Some(TODAY))
                .padding(gpui::px(0.0))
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
