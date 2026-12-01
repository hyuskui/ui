//! Input
//!
//! Type a date or pick one: the field parses what you type, and the calendar button opens a
//! picker. The down arrow opens it too.
//! @order 4

use gpui::{div, prelude::*, px, Context, Entity, KeyDownEvent, SharedString, Subscription, Window};

use crate::icons::{icon, CALENDAR};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::calendar::{Calendar, CivilDate, MONTH_NAMES};
use crate::ui::field::Field;
use crate::ui::input::{InputEvent, TextInput};
use crate::ui::input_group::InputGroup;
use crate::ui::popover::{Align, Popover, Side};

const TODAY: CivilDate = CivilDate { year: 2026, month: 12, day: 1 };
const START: CivilDate = CivilDate { year: 2025, month: 6, day: 1 };

/// "June 01, 2025", like `toLocaleDateString("en-US", { day: "2-digit", month: "long", year: "numeric" })`.
fn format_date(date: CivilDate) -> SharedString {
    format!("{} {:02}, {}", date.month_name(), date.day, date.year).into()
}

/// Reads "June 1, 2025" or "June 01 2025", as `new Date(text)` would.
fn parse_date(text: &str) -> Option<CivilDate> {
    let mut parts = text.split(|c: char| c == ' ' || c == ',').filter(|part| !part.is_empty());
    let month = parts.next()?.to_lowercase();
    let month = MONTH_NAMES.iter().position(|name| name.to_lowercase().starts_with(&month) && month.len() >= 3)?;
    let day = parts.next()?.parse().ok()?;
    let year = parts.next()?.parse().ok()?;
    CivilDate::new(year, month as u8 + 1, day)
}

pub struct DatePickerInput {
    open: bool,
    date: Option<CivilDate>,
    month: CivilDate,
    input: Option<(Entity<TextInput>, Subscription)>,
}

impl Default for DatePickerInput {
    fn default() -> Self {
        Self { open: false, date: Some(START), month: START, input: None }
    }
}

impl Render for DatePickerInput {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let input = match &self.input {
            Some((input, _)) => input.clone(),
            None => {
                let input = cx.new(|cx| TextInput::new(cx).placeholder("June 01, 2025").default_value(format_date(START)));
                let subscription = cx.subscribe(&input, |this, _, event: &InputEvent, cx| {
                    if let InputEvent::Change(text) = event {
                        if let Some(date) = parse_date(text) {
                            this.date = Some(date);
                            this.month = date;
                            cx.notify();
                        }
                    }
                });
                self.input = Some((input.clone(), subscription));
                input
            }
        };

        let field_input = input.clone();
        let calendar = Calendar::new("date-picker-input-calendar", self.month)
            .today(Some(TODAY))
            .selected(self.date)
            .on_month_change(cx.listener(|this, month: &CivilDate, _, cx| {
                this.month = *month;
                cx.notify();
            }))
            .on_select(cx.listener(move |this, date: &CivilDate, window, cx| {
                this.date = Some(*date);
                this.open = false;
                field_input.update(cx, |input, cx| input.set_text(format_date(*date), window, cx));
                cx.notify();
            }));

        let picker = Popover::new("date-picker-input-popover", self.open)
            .side(Side::Bottom)
            .align(Align::End)
            .padded(false)
            .width(px(214.0))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .trigger(
                Button::new("date-picker-input-trigger", "")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .icon_only()
                    .leading(icon(CALENDAR).text_color(cx.theme().foreground)),
            )
            .child(calendar);

        div()
            .w(px(192.0))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if event.keystroke.key == "down" && !this.open {
                    this.open = true;
                    cx.notify();
                    cx.stop_propagation();
                }
            }))
            .child(Field::new().label("Subscription Date").child(InputGroup::new(input).trailing(picker)))
    }
}
