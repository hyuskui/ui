//! Natural Language Picker
//!
//! Type a date in plain words, such as "tomorrow" or "in 2 weeks", and the picker follows it.
//! @order 6

use gpui::{div, prelude::*, px, Context, Entity, FontWeight, KeyDownEvent, SharedString, Subscription, Window};

use crate::icons::{icon, CALENDAR};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::calendar::{CaptionLayout, Calendar, CivilDate};
use crate::ui::field::Field;
use crate::ui::input::{InputEvent, TextInput};
use crate::ui::input_group::InputGroup;
use crate::ui::popover::{Align, Popover, Side};

/// Fixed so the preview looks the same every day; pass your app's real date instead.

/// "December 03, 2026".
fn format_date(date: CivilDate) -> SharedString {
    format!("{} {:02}, {}", date.month_name(), date.day, date.year).into()
}

/// A few of the phrases chrono-node understands: today, tomorrow, yesterday, next week, and
/// "in N days/weeks/months".
fn parse_date(text: &str) -> Option<CivilDate> {
    let text = text.trim().to_lowercase();
    match text.as_str() {
        "today" | "now" => return Some(CivilDate::today()),
        "tomorrow" => return Some(CivilDate::today().add_days(1)),
        "yesterday" => return Some(CivilDate::today().add_days(-1)),
        "next week" => return Some(CivilDate::today().add_days(7)),
        "next month" => return Some(CivilDate::today().add_months(1)),
        _ => {}
    }
    let rest = text.strip_prefix("in ")?;
    let (count, unit) = rest.split_once(' ')?;
    let count: i64 = match count {
        "a" | "an" | "one" => 1,
        "two" => 2,
        "three" => 3,
        number => number.parse().ok()?,
    };
    match unit.trim_end_matches('s') {
        "day" => Some(CivilDate::today().add_days(count)),
        "week" => Some(CivilDate::today().add_days(count * 7)),
        "month" => Some(CivilDate::today().add_months(count as i32)),
        _ => None,
    }
}

pub struct DatePickerNaturalLanguage {
    open: bool,
    date: Option<CivilDate>,
    month: CivilDate,
    input: Option<(Entity<TextInput>, Subscription)>,
}

impl Default for DatePickerNaturalLanguage {
    fn default() -> Self {
        let date = parse_date("In 2 days");
        Self { open: false, date, month: date.unwrap_or(CivilDate::today()), input: None }
    }
}

impl Render for DatePickerNaturalLanguage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let input = match &self.input {
            Some((input, _)) => input.clone(),
            None => {
                let input = cx.new(|cx| TextInput::new(cx).placeholder("Tomorrow or next week").default_value("In 2 days"));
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
        let theme = cx.theme();
        let muted = theme.muted_foreground;

        let field_input = input.clone();
        let calendar = Calendar::new("date-picker-natural-calendar", self.month)
            .today(Some(CivilDate::today()))
            .caption_layout(CaptionLayout::Dropdown)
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

        let picker = Popover::new("date-picker-natural-popover", self.open)
            .side(Side::Bottom)
            .align(Align::End)
            .padded(false)
            .width(px(214.0))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .trigger(
                Button::new("date-picker-natural-trigger", "")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .icon_only()
                    .leading(icon(CALENDAR).text_color(cx.theme().foreground)),
            )
            .child(calendar);

        let published = self.date.map(format_date).unwrap_or_default();
        let date_words: Vec<String> = published.split(' ').map(str::to_string).collect();
        div()
            .w(px(320.0))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if event.keystroke.key == "down" && !this.open {
                    this.open = true;
                    cx.notify();
                    cx.stop_propagation();
                }
            }))
            .child(
                Field::new().label("Schedule Date").child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(InputGroup::new(input).trailing(picker))
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .px_1()
                                .text_sm()
                                .text_color(muted)
                                // One item per word, so the line wraps inside the date too.
                                .gap_x(px(3.5))
                                .children("Your post will be published on".split(' ').map(|word| div().child(word)))
                                .children(date_words.into_iter().map(|word| {
                                    div().font_weight(FontWeight::MEDIUM).child(word)
                                }))
                                // The full stop follows the date without a space.
                                .child(div().ml(px(-3.5)).child("."))
                        ),
                ),
            )
    }
}
