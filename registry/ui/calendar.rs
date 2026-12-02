use std::{cell::Cell, rc::Rc, sync::Arc};

use gpui::{
    div, prelude::*, px, svg, AnimationExt, App, ElementId, Entity, FontWeight, Hsla,
    Interpolate, Pixels, SharedString, SpringAnimation, SpringAnimationElement, SpringConfig,
    Window,
};

use crate::icons::{CHEVRON_DOWN, CHEVRON_LEFT, CHEVRON_RIGHT};
use crate::theme::ActiveTheme;
use crate::ui::popover::{Align, Popover, Side};

/// shadcn's `--cell-size`: `--spacing(7)`.
pub const CELL_SIZE: Pixels = px(28.0);
/// The `p-2` around the month grid.
const PADDING: Pixels = px(8.0);
/// The gap between months shown side by side (`gap-4`).
const MONTH_GAP: Pixels = px(16.0);

/// The calendar's outer width at the default cell size, for sizing a popover or card around it.
pub const CALENDAR_WIDTH: Pixels = px(7.0 * 28.0 + 2.0 * 8.0);

pub const MONTH_SHORT_NAMES: [&str; 12] =
    ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

pub const MONTH_NAMES: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September",
    "October", "November", "December",
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Weekday {
    #[default]
    Sunday,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

impl Weekday {
    const ALL: [Weekday; 7] = [
        Weekday::Sunday,
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
        Weekday::Saturday,
    ];

    /// 0 for Sunday through 6 for Saturday.
    pub fn index(self) -> usize {
        self as usize
    }

    pub fn short_name(self) -> &'static str {
        ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"][self.index()]
    }
}

pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Returns 0 for a month outside 1..=12.
pub fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

/// A day in the proleptic Gregorian calendar, with no time or time zone. Fields are ordered
/// year, month, day so the derived ordering is chronological.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CivilDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl CivilDate {
    /// `None` for dates that don't exist, such as February 30.
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        (day >= 1 && day <= days_in_month(year, month)).then_some(Self { year, month, day })
    }

    /// Today on the local clock: the browser's on the web (where `SystemTime::now()` panics),
    /// the C library's local time on Unix and Windows, and the UTC date on any other target.
    pub fn today() -> Self {
        #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
        {
            let now = js_sys::Date::new_0();
            Self::new(now.get_full_year() as i32, now.get_month() as u8 + 1, now.get_date() as u8)
                .unwrap_or(Self { year: 1970, month: 1, day: 1 })
        }
        #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
        {
            local_today().unwrap_or_else(|| {
                let seconds = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |elapsed| elapsed.as_secs() as i64);
                Self::from_days(seconds.div_euclid(86_400))
            })
        }
    }

    /// Days since 1970-01-01, after Howard Hinnant's `days_from_civil`: shifting the year to
    /// start in March puts the leap day last, so every month before it has a fixed offset.
    pub fn to_days(self) -> i64 {
        let month = self.month as i64;
        let year = self.year as i64 - (month <= 2) as i64;
        let era = year.div_euclid(400);
        let year_of_era = year.rem_euclid(400);
        let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + self.day as i64 - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        era * 146_097 + day_of_era - 719_468
    }

    /// The inverse of [`CivilDate::to_days`].
    pub fn from_days(days: i64) -> Self {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let day_of_era = z.rem_euclid(146_097);
        let year_of_era =
            (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted_month = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
        let month = if shifted_month < 10 { shifted_month + 3 } else { shifted_month - 9 };
        let year = year_of_era + era * 400 + (month <= 2) as i64;
        Self {
            year: year as i32,
            month: month as u8,
            day: day as u8,
        }
    }

    pub fn weekday(self) -> Weekday {
        // 1970-01-01 was a Thursday.
        Weekday::ALL[(self.to_days() + 4).rem_euclid(7) as usize]
    }

    pub fn add_days(self, days: i64) -> Self {
        Self::from_days(self.to_days() + days)
    }

    /// Moves by whole months, clamping the day so January 31 plus one month is February 28/29.
    pub fn add_months(self, months: i32) -> Self {
        let index = self.year * 12 + (self.month as i32 - 1) + months;
        let year = index.div_euclid(12);
        let month = (index.rem_euclid(12) + 1) as u8;
        Self {
            year,
            month,
            day: self.day.min(days_in_month(year, month)),
        }
    }

    pub fn first_of_month(self) -> Self {
        Self { day: 1, ..self }
    }

    pub fn same_month(self, other: Self) -> bool {
        self.year == other.year && self.month == other.month
    }

    pub fn month_name(self) -> &'static str {
        MONTH_NAMES[(self.month.clamp(1, 12) - 1) as usize]
    }

    /// The first day of the week containing this day.
    pub fn start_of_week(self, week_starts_on: Weekday) -> Self {
        let back = (self.weekday().index() + 7 - week_starts_on.index()) % 7;
        self.add_days(-(back as i64))
    }

    /// The week number as react-day-picker shows it with `showWeekNumber` (date-fns `getWeek`):
    /// week 1 is the week that contains January 1.
    pub fn week_number(self, week_starts_on: Weekday) -> u32 {
        let start = self.start_of_week(week_starts_on);
        let first_of = |year: i32| CivilDate { year, month: 1, day: 1 }.start_of_week(week_starts_on);
        // The week belongs to next year once it reaches the week holding next January 1.
        let year = if start >= first_of(self.year + 1) { self.year + 1 } else { self.year };
        ((start.to_days() - first_of(year).to_days()) / 7 + 1) as u32
    }
}

/// A date range being picked. `end` stays `None` until the second click.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DateRange {
    pub start: Option<CivilDate>,
    pub end: Option<CivilDate>,
}

impl DateRange {
    pub fn new(start: Option<CivilDate>, end: Option<CivilDate>) -> Self {
        Self { start, end }
    }

    /// The range after clicking `day`: the first click starts a range, the second closes it
    /// (swapping ends if needed), and a click on a complete range starts over.
    pub fn extend(self, day: CivilDate) -> Self {
        match (self.start, self.end) {
            (Some(start), None) if day >= start => Self::new(Some(start), Some(day)),
            (Some(start), None) => Self::new(Some(day), Some(start)),
            _ => Self::new(Some(day), None),
        }
    }

    pub fn contains(self, day: CivilDate) -> bool {
        match (self.start, self.end) {
            (Some(start), Some(end)) => start <= day && day <= end,
            (Some(start), None) => start == day,
            _ => false,
        }
    }
}

type DateHandler = Rc<dyn Fn(&CivilDate, &mut Window, &mut App) + 'static>;
type RangeHandler = Rc<dyn Fn(&DateRange, &mut Window, &mut App) + 'static>;
type DayTest = Rc<dyn Fn(CivilDate) -> bool + 'static>;
type DayNote = Rc<dyn Fn(CivilDate) -> Option<SharedString> + 'static>;

/// How the month is named above the grid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CaptionLayout {
    /// "December 2026".
    #[default]
    Label,
    /// A month and a year dropdown, like react-day-picker's `captionLayout="dropdown"`.
    Dropdown,
}

/// Which shadcn style the calendar follows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CalendarStyle {
    /// base-nova, the docs' style.
    #[default]
    Nova,
    /// new-york-v4, which shadcn's blocks still use: weekday names keep `text-sm`'s line-height
    /// ratio (18.3px on 12.8px text), and the caption stays at the 32px `--cell-size` when the
    /// day cells are widened.
    NewYork,
}

/// A month grid for picking a single date or a range. The parent view owns the displayed
/// month and the selection: `on_month_change` and `on_select` / `on_range_change` ask it to
/// update them. Setting `range` switches the calendar to range selection.
#[derive(IntoElement)]
pub struct Calendar {
    id: ElementId,
    month: CivilDate,
    today: Option<CivilDate>,
    week_starts_on: Weekday,
    selected: Option<CivilDate>,
    range: Option<DateRange>,
    on_select: Option<DateHandler>,
    on_range_change: Option<RangeHandler>,
    on_month_change: Option<DateHandler>,
    months: usize,
    cell: Pixels,
    padding: Pixels,
    caption: CaptionLayout,
    start_month: Option<CivilDate>,
    end_month: Option<CivilDate>,
    week_numbers: bool,
    fixed_weeks: bool,
    long_months: bool,
    disabled: Option<DayTest>,
    struck: Option<DayTest>,
    note: Option<DayNote>,
    today_primary: bool,
    days_at_top: bool,
    style: CalendarStyle,
}

impl Calendar {
    /// `month` is any day in the (first) month to show.
    pub fn new(id: impl Into<ElementId>, month: CivilDate) -> Self {
        Self {
            id: id.into(),
            month: month.first_of_month(),
            today: None,
            week_starts_on: Weekday::default(),
            selected: None,
            range: None,
            on_select: None,
            on_range_change: None,
            on_month_change: None,
            months: 1,
            cell: CELL_SIZE,
            padding: PADDING,
            caption: CaptionLayout::default(),
            start_month: None,
            end_month: None,
            week_numbers: false,
            fixed_weeks: false,
            long_months: false,
            disabled: None,
            struck: None,
            note: None,
            today_primary: false,
            days_at_top: false,
            style: CalendarStyle::default(),
        }
    }

    pub fn style(mut self, style: CalendarStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets each day's number on a 20px line at the top of its cell rather than centring it,
    /// as shadcn's sidebar blocks render their calendar (their cells hold no day button).
    pub fn days_at_top(mut self, at_top: bool) -> Self {
        self.days_at_top = at_top;
        self
    }

    /// Fills today with the primary color instead of a muted square, like the calendars in
    /// shadcn's sidebar blocks (`[&_[role=gridcell].bg-accent]:bg-sidebar-primary`).
    pub fn today_primary(mut self, primary: bool) -> Self {
        self.today_primary = primary;
        self
    }

    /// The day to mark as today. Pass it in from your app's clock: the calendar has none of its
    /// own, because `SystemTime::now()` panics on wasm32-unknown-unknown.
    pub fn today(mut self, today: Option<CivilDate>) -> Self {
        self.today = today;
        self
    }

    pub fn week_starts_on(mut self, weekday: Weekday) -> Self {
        self.week_starts_on = weekday;
        self
    }

    /// The selected day in single selection.
    pub fn selected(mut self, selected: Option<CivilDate>) -> Self {
        self.selected = selected;
        self
    }

    /// Receives the clicked day in single selection.
    pub fn on_select(mut self, handler: impl Fn(&CivilDate, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// The selected range; switches to range selection.
    pub fn range(mut self, range: DateRange) -> Self {
        self.range = Some(range);
        self
    }

    /// Receives the *next* range, already extended by the clicked day.
    pub fn on_range_change(
        mut self,
        handler: impl Fn(&DateRange, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_range_change = Some(Rc::new(handler));
        self
    }

    /// Receives the first day of the month to show next.
    pub fn on_month_change(
        mut self,
        handler: impl Fn(&CivilDate, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_month_change = Some(Rc::new(handler));
        self
    }

    /// How many months to show side by side (`numberOfMonths`).
    pub fn months(mut self, months: usize) -> Self {
        self.months = months.max(1);
        self
    }

    /// The size of a day cell (`--cell-size`), 28px by default.
    pub fn cell_size(mut self, cell: impl Into<Pixels>) -> Self {
        self.cell = cell.into();
        self
    }

    /// The padding around the grid, 8px by default; 0 inside a card.
    pub fn padding(mut self, padding: impl Into<Pixels>) -> Self {
        self.padding = padding.into();
        self
    }

    pub fn caption_layout(mut self, caption: CaptionLayout) -> Self {
        self.caption = caption;
        self
    }

    /// The earliest month to navigate to.
    pub fn start_month(mut self, month: Option<CivilDate>) -> Self {
        self.start_month = month.map(CivilDate::first_of_month);
        self
    }

    /// The latest month to navigate to.
    pub fn end_month(mut self, month: Option<CivilDate>) -> Self {
        self.end_month = month.map(CivilDate::first_of_month);
        self
    }

    /// Adds a column with each week's number (`showWeekNumber`).
    pub fn week_numbers(mut self, show: bool) -> Self {
        self.week_numbers = show;
        self
    }

    /// Always draws six weeks, so the height doesn't change between months (`fixedWeeks`).
    pub fn fixed_weeks(mut self, fixed: bool) -> Self {
        self.fixed_weeks = fixed;
        self
    }

    /// Names months in full in the dropdown caption ("December" rather than "Dec").
    pub fn long_month_names(mut self, long: bool) -> Self {
        self.long_months = long;
        self
    }

    /// Days that can't be picked: dimmed and inert.
    pub fn disabled(mut self, test: impl Fn(CivilDate) -> bool + 'static) -> Self {
        self.disabled = Some(Rc::new(test));
        self
    }

    /// Days that can't be picked because they are taken: struck through at full strength,
    /// like shadcn's booked dates.
    pub fn booked(mut self, test: impl Fn(CivilDate) -> bool + 'static) -> Self {
        self.struck = Some(Rc::new(test));
        self
    }

    /// A small second line under a day's number, such as a price.
    pub fn day_note(mut self, note: impl Fn(CivilDate) -> Option<SharedString> + 'static) -> Self {
        self.note = Some(Rc::new(note));
        self
    }
}

impl RenderOnce for Calendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let calendar_id = Arc::new(self.id.clone());
        let clear = gpui::transparent_black();
        let cell = self.cell;
        // `--cell-radius` is `rounded-md`; day and nav buttons keep the button's `rounded-lg`.
        let cell_radius = theme.radius_md();
        let button_radius = theme.radius_lg();
        let first_month = self.month;
        let last_month = first_month.add_months(self.months as i32 - 1);
        // A dropdown caption bounds the years it offers, as react-day-picker does: up to the end
        // of the current year unless told otherwise.
        let this_year = self.today.map_or(first_month.year, |today| today.year);
        let (start_month, end_month) = match self.caption {
            CaptionLayout::Dropdown => (
                Some(self.start_month.unwrap_or(CivilDate { year: this_year - 100, month: 1, day: 1 })),
                Some(self.end_month.unwrap_or(CivilDate { year: this_year, month: 12, day: 1 })),
            ),
            CaptionLayout::Label => (self.start_month, self.end_month),
        };
        let can_go_back = start_month.is_none_or(|start| first_month > start);
        let can_go_forward = end_month.is_none_or(|end| last_month < end);

        let new_york = self.style == CalendarStyle::NewYork;
        let caption_height = if new_york { cell.min(px(32.0)) } else { cell };
        // Ghost icon buttons, like shadcn's: the hover background eases in and out.
        let mut nav_button = |id: &'static str, icon: &'static [u8], target: CivilDate, enabled: bool| {
            let handler = self.on_month_change.clone().filter(|_| enabled);
            let key = ElementId::NamedChild(calendar_id.clone(), id.into());
            let ease = ease_state(key.clone(), window, cx);
            let hovered = ease.read(cx).hovered && enabled;
            let paint = Paint { bg: if hovered { theme.muted } else { clear }, fg: theme.foreground, border: clear };
            let button = div()
                .id(id)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(caption_height)
                .rounded(button_radius)
                .when(enabled, |this| this.cursor_pointer())
                .when(!enabled, |this| this.opacity(0.5))
                .on_hover(track_hover(&ease))
                .when_some(handler, |this, handler| {
                    this.on_click(move |_, window, cx| handler(&target, window, cx))
                })
                .child(svg().data(icon).flex_none().size(px(16.0)).text_color(theme.foreground));
            ease_to(button, key, &ease, paint, cx, |this, paint| this.bg(paint.bg))
        };
        let previous = nav_button("previous-month", CHEVRON_LEFT, first_month.add_months(-1), can_go_back);
        let next = nav_button("next-month", CHEVRON_RIGHT, first_month.add_months(1), can_go_forward);
        // react-day-picker lays the nav over the captions, across every month shown.
        let nav = div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .flex()
            .items_center()
            .justify_between()
            .child(previous)
            .child(next);

        let range = self.range;
        let complete_range = range.and_then(|r| r.start.zip(r.end));
        let grid_width = cell * (7 + self.week_numbers as usize) as f32;

        let mut month_views = Vec::with_capacity(self.months);
        for index in 0..self.months {
            let month = first_month.add_months(index as i32);

            let caption = match self.caption {
                CaptionLayout::Label => div()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .line_height(px(20.0))
                    .child(SharedString::from(format!("{} {}", month.month_name(), month.year)))
                    .into_any_element(),
                CaptionLayout::Dropdown => {
                    let (start, end) = (start_month.unwrap_or(month), end_month.unwrap_or(month));
                    let names = if self.long_months { MONTH_NAMES } else { MONTH_SHORT_NAMES };
                    let months: Vec<(SharedString, CivilDate)> = (1..=12u8)
                        .map(|m| CivilDate { year: month.year, month: m, day: 1 })
                        .filter(|m| *m >= start && *m <= end)
                        .map(|m| (names[(m.month.clamp(1, 12) - 1) as usize].into(), m))
                        .collect();
                    let years: Vec<(SharedString, CivilDate)> = (start.year..=end.year)
                        .rev()
                        .map(|year| {
                            let target = CivilDate { year, month: month.month, day: 1 }.clamp(start, end);
                            (year.to_string().into(), target)
                        })
                        .collect();
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap_1p5()
                        .child(self.dropdown(
                            ("month-dropdown", index),
                            names[(month.month.clamp(1, 12) - 1) as usize].into(),
                            months,
                            month,
                            window,
                            cx,
                        ))
                        .child(self.dropdown(
                            ("year-dropdown", index),
                            month.year.to_string().into(),
                            years,
                            month,
                            window,
                            cx,
                        ))
                        .into_any_element()
                }
            };
            let caption =
                div().flex().items_center().justify_center().w_full().h(caption_height).px(caption_height).child(caption);

            let weekdays = div()
                .flex()
                .when(self.week_numbers, |this| this.child(div().w(cell).flex_none()))
                .children((0..7).map(|offset| {
                    let weekday = Weekday::ALL[(self.week_starts_on.index() + offset) % 7];
                    div()
                        .flex_1()
                        .flex()
                        .justify_center()
                        // shadcn's `text-[0.8rem]`.
                        .text_size(px(12.8))
                        .line_height(px(if new_york { 12.8 * 20.0 / 14.0 } else { 22.4 }))
                        .text_color(theme.muted_foreground)
                        .child(weekday.short_name())
                }));

            // Leading days from the previous month fill the first week; only as many weeks are
            // drawn as the month spans unless `fixed_weeks` asks for six.
            let lead = (month.weekday().index() + 7 - self.week_starts_on.index()) % 7;
            let first_cell = month.add_days(-(lead as i64));
            let weeks = if self.fixed_weeks {
                6
            } else {
                (lead + days_in_month(month.year, month.month) as usize).div_ceil(7)
            };

            let mut rows = Vec::with_capacity(weeks);
            for week in 0..weeks {
                let mut row = div().flex().mt_2();
                if self.week_numbers {
                    let number = first_cell.add_days(week as i64 * 7).week_number(self.week_starts_on);
                    row = row.child(
                        div()
                            .size(cell)
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(12.8))
                            .text_color(theme.muted_foreground)
                            .child(SharedString::from(format!("{number:02}"))),
                    );
                }
                for col in 0..7 {
                    let ix = week * 7 + col;
                    let day = first_cell.add_days(ix as i64);
                    let outside = !day.same_month(month);
                    let (is_start, is_end, in_range) = match range {
                        Some(range) => (range.start == Some(day), range.end == Some(day), range.contains(day)),
                        None => (false, false, false),
                    };
                    let complete = complete_range.is_some_and(|(start, end)| start != end);
                    let middle = complete && in_range && !is_start && !is_end;
                    let edge = complete && (is_start || is_end);
                    let selected = match range {
                        Some(_) => in_range,
                        None => self.selected == Some(day),
                    };
                    let primary = match range {
                        Some(_) => is_start || is_end,
                        None => selected,
                    };
                    let is_today = self.today == Some(day);
                    // Today drawn like a selected day, as the blocks' calendars override it.
                    let primary = primary || (self.today_primary && is_today && !middle);
                    // Days past the months you can navigate to are left blank, as
                    // react-day-picker hides them.
                    let hidden = start_month.is_some_and(|start| day < start)
                        || end_month.is_some_and(|end| day.first_of_month() > end);
                    if hidden {
                        row = row.child(div().size(cell).flex_none());
                        continue;
                    }
                    let struck = self.struck.as_ref().is_some_and(|test| test(day));
                    let disabled = struck || self.disabled.as_ref().is_some_and(|test| test(day));
                    let note = self.note.as_ref().filter(|_| !outside).and_then(|note| note(day));

                    let on_select = self.on_select.clone();
                    let on_range_change = self.on_range_change.clone();
                    let on_month_change = self.on_month_change.clone();

                    // Keyed by date, so cells of a newly shown month mount fresh instead of fading.
                    let key = ElementId::NamedChild(
                        calendar_id.clone(),
                        format!("day-{}-{}-{}-{}", index, day.year, day.month, day.day).into(),
                    );
                    let ease = ease_state(key.clone(), window, cx);
                    let hovered = ease.read(cx).hovered && !primary && !disabled;
                    let fg_rest = if outside || disabled { theme.muted_foreground } else { theme.foreground };
                    // Selection and hover ease like shadcn's day buttons (`transition-all`).
                    let (bg, fg) = if primary {
                        (theme.primary, theme.primary_foreground)
                    } else if middle {
                        (theme.muted, theme.foreground)
                    } else if hovered {
                        (theme.muted, theme.foreground)
                    } else {
                        (clear, fg_rest)
                    };
                    let paint = Paint { bg, fg, border: clear };
                    // A selected cell at the start or end of a week rounds its outer side.
                    let first_col = col == 0;
                    let last_col = col == 6;

                    let mut day_button = div()
                        .id(("day", index * 64 + ix))
                        .size_full()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .items_center()
                        .when(!self.days_at_top, |this| this.justify_center().line_height(px(14.0)))
                        .when(self.days_at_top, |this| this.justify_start().line_height(px(20.0)))
                        .text_sm()
                        .map(|this| {
                            if middle {
                                this.when(first_col, |this| this.rounded_l(cell_radius))
                                    .when(last_col, |this| this.rounded_r(cell_radius))
                            } else if edge {
                                this.rounded(cell_radius)
                            } else {
                                this.rounded(button_radius)
                            }
                        })
                        .when(!disabled, |this| this.cursor_pointer())
                        .on_hover(track_hover(&ease))
                        .child(
                            div()
                                .when(struck, |this| {
                                    this.line_through()
                                })
                                .child(SharedString::from(day.day.to_string())),
                        )
                        .children(note.map(|note| div().text_xs().opacity(0.7).child(note)));
                    if !disabled {
                        day_button = day_button.on_click(move |_, window, cx| {
                            match range {
                                Some(range) => {
                                    if let Some(handler) = &on_range_change {
                                        handler(&range.extend(day), window, cx);
                                    }
                                }
                                None => {
                                    if let Some(handler) = &on_select {
                                        handler(&day, window, cx);
                                    }
                                }
                            }
                            // Picking a neighbouring month's day brings that month into view.
                            if outside {
                                if let Some(handler) = &on_month_change {
                                    handler(&day.first_of_month(), window, cx);
                                }
                            }
                        });
                    }

                    // The cell behind the button: today's muted square, and the muted band
                    // that joins a range's ends to its middle.
                    let cell_bg = if edge || (is_today && !middle && !self.today_primary) { theme.muted } else { clear };
                    let half = cell / 2.0;
                    row = row.child(
                        div()
                            .relative()
                            .size(cell)
                            .flex_none()
                            .when(disabled && !struck, |this| this.opacity(0.5))
                            .bg(cell_bg)
                            .map(|this| {
                                if edge {
                                    this.when(is_start, |this| this.rounded_l(cell_radius))
                                        .when(is_end, |this| this.rounded_r(cell_radius))
                                } else if is_today && !selected {
                                    this.rounded(cell_radius)
                                } else {
                                    this
                                }
                            })
                            // The `after:` strip carries the band under the end's rounded side.
                            .when(edge, |this| {
                                this.child(
                                    div()
                                        .absolute()
                                        .top_0()
                                        .bottom_0()
                                        .w(half.min(px(16.0)))
                                        .bg(theme.muted)
                                        .when(is_start && !is_end, |this| this.right_0())
                                        .when(is_end && !is_start, |this| this.left_0()),
                                )
                            })
                            .child(
                                div().relative().size_full().child(ease_to(day_button, key, &ease, paint, cx, |this, paint| {
                                    this.bg(paint.bg).text_color(paint.fg)
                                })),
                            ),
                    );
                }
                rows.push(row);
            }

            month_views.push(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .w(grid_width)
                    .child(caption)
                    .child(div().flex().flex_col().child(weekdays).children(rows)),
            );
        }

        div()
            .id(self.id)
            .p(self.padding)
            .text_color(theme.foreground)
            .child(
                div()
                    .relative()
                    .flex()
                    .gap(MONTH_GAP)
                    .children(month_views)
                    .child(nav),
            )
    }
}

impl Calendar {
    /// One of the dropdown caption's pickers: the current value with a chevron, opening a list
    /// of the months or years to jump to.
    fn dropdown(
        &self,
        id: (&'static str, usize),
        label: SharedString,
        options: Vec<(SharedString, CivilDate)>,
        current: CivilDate,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let theme = cx.theme().clone();
        let key = ElementId::NamedChild(Arc::new(self.id.clone()), format!("{}-{}", id.0, id.1).into());
        let open_state = window.use_keyed_state(key.clone(), cx, |_, _| false);
        let open = *open_state.read(cx);
        let handler = self.on_month_change.clone();
        let selected_label = label.clone();

        let trigger = div()
            .id(key.clone())
            .flex()
            .items_center()
            .gap_1()
            .rounded(theme.radius_md())
            .text_sm()
            .font_weight(FontWeight::MEDIUM)
            .line_height(px(20.0))
            .cursor_pointer()
            .child(label)
            .child(svg().data(CHEVRON_DOWN).size(px(14.0)).text_color(theme.muted_foreground));

        let list_state = open_state.clone();
        let items = options.into_iter().enumerate().map(move |(ix, (text, target))| {
            let handler = handler.clone();
            let close = list_state.clone();
            let chosen = text == selected_label;
            div()
                .id(("option", ix))
                .flex()
                .items_center()
                .h(px(28.0))
                .px_2()
                .rounded(theme.radius_md())
                .text_sm()
                .cursor_pointer()
                .when(chosen, |this| this.font_weight(FontWeight::MEDIUM))
                .hover(|this| this.bg(theme.accent))
                .on_click(move |_, window, cx| {
                    close.update(cx, |open, cx| {
                        *open = false;
                        cx.notify();
                    });
                    if target != current {
                        if let Some(handler) = &handler {
                            handler(&target, window, cx);
                        }
                    }
                })
                .child(text)
        });

        let toggle = open_state.clone();
        Popover::new(key, open)
            .side(Side::Bottom)
            .align(Align::Start)
            .width(px(96.0))
            .padded(false)
            .on_open_change(move |open, _, cx| {
                toggle.update(cx, |state, cx| {
                    *state = *open;
                    cx.notify();
                })
            })
            .trigger(trigger)
            .child(
                div()
                    .id("options")
                    .max_h(px(240.0))
                    .overflow_y_scroll()
                    .p_1()
                    .flex()
                    .flex_col()
                    .children(items),
            )
    }
}

/// shadcn's `transition-colors` (150ms) as a critically damped spring: quick, no overshoot.
const EASE: SpringConfig = SpringConfig::new(900.0, 60.0, 1.0);

/// The colors a control eases between as it is hovered or changes state.
#[derive(Clone, Copy, PartialEq)]
struct Paint {
    bg: Hsla,
    fg: Hsla,
    border: Hsla,
}

impl Paint {
    fn mix(self, to: Self, t: f32) -> Self {
        Self {
            bg: mix(self.bg, to.bg, t),
            fg: mix(self.fg, to.fg, t),
            border: mix(self.border, to.border, t),
        }
    }
}

/// Blends like CSS: a transparent end only fades the other color in or out, rather than
/// passing through a dark gray.
fn mix(from: Hsla, to: Hsla, t: f32) -> Hsla {
    let from = if from.a == 0.0 { to.opacity(0.0) } else { from };
    let to = if to.a == 0.0 { from.opacity(0.0) } else { to };
    Hsla::interpolate(from, to, t)
}

/// One control's hover flag and color transition, kept across frames.
#[derive(Default)]
struct Ease {
    hovered: bool,
    /// The colors eased from and to; `None` before the first render.
    from_to: Option<(Paint, Paint)>,
    /// Every new target moves the spring on by one, so an interrupted transition keeps its
    /// velocity; `start` is where the current one began.
    start: f32,
    run: f32,
    /// What the spring painted last and at which position, where the next transition starts.
    shown: Rc<Cell<Option<(Paint, f32)>>>,
}

fn ease_state(key: ElementId, window: &mut Window, cx: &mut App) -> Entity<Ease> {
    window.use_keyed_state(key, cx, |_, _| Ease::default())
}

/// An `on_hover` listener that records hover in `ease`, re-rendering only on a change.
fn track_hover(ease: &Entity<Ease>) -> impl Fn(&bool, &mut Window, &mut App) + 'static {
    let ease = ease.clone();
    move |hovered, _, cx| {
        ease.update(cx, |ease, cx| {
            if ease.hovered != *hovered {
                ease.hovered = *hovered;
                cx.notify();
            }
        })
    }
}

/// Paints `element` with colors easing toward `target` from whatever was showing, like a CSS
/// color transition. A newly mounted element starts at `target`, so nothing fades in on load.
fn ease_to<E: IntoElement + 'static>(
    element: E,
    id: ElementId,
    ease: &Entity<Ease>,
    target: Paint,
    cx: &mut App,
    paint: impl FnOnce(E, Paint) -> E + 'static,
) -> SpringAnimationElement<E> {
    let (from, start, run, shown) = ease.update(cx, |ease, _| {
        match ease.from_to {
            Some((_, to)) if to == target => {}
            Some((_, to)) => {
                let (shown, position) = ease.shown.get().unwrap_or((to, ease.run));
                ease.from_to = Some((shown, target));
                ease.start = position;
                ease.run += 1.0;
            }
            None => ease.from_to = Some((target, target)),
        }
        let from = ease.from_to.map_or(target, |(from, _)| from);
        (from, ease.start, ease.run, ease.shown.clone())
    });
    element.with_spring(id, SpringAnimation::new(EASE).to(run), move |element, position| {
        let span = run - start;
        let t = if span > 0.0 { ((position - start) / span).clamp(0.0, 1.0) } else { 1.0 };
        let now = from.mix(target, t);
        shown.set(Some((now, position)));
        paint(element, now)
    })
}

/// Today's local date from the C library, without a date crate: `localtime_r` on Unix and
/// `GetLocalTime` on Windows. `None` on other targets, or if the call fails.
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
fn local_today() -> Option<CivilDate> {
    #[cfg(unix)]
    {
        use std::os::raw::{c_int, c_long};
        // The leading fields of C's `struct tm`, which every Unix lays out the same way, with
        // room after them for the platform's extra fields (`tm_gmtoff`, `tm_zone`, ...).
        #[repr(C)]
        struct Tm {
            sec: c_int,
            min: c_int,
            hour: c_int,
            mday: c_int,
            mon: c_int,
            year: c_int,
            wday: c_int,
            yday: c_int,
            isdst: c_int,
            rest: [u64; 8],
        }
        unsafe extern "C" {
            fn time(out: *mut c_long) -> c_long;
            fn localtime_r(time: *const c_long, out: *mut Tm) -> *mut Tm;
        }
        // SAFETY: `time` accepts a null pointer, and `localtime_r` writes only into `tm`, which
        // is zeroed and larger than any platform's `struct tm`.
        unsafe {
            let now = time(std::ptr::null_mut());
            let mut tm: Tm = std::mem::zeroed();
            if localtime_r(&now, &mut tm).is_null() {
                return None;
            }
            CivilDate::new(tm.year + 1900, (tm.mon + 1) as u8, tm.mday as u8)
        }
    }
    #[cfg(windows)]
    {
        #[repr(C)]
        struct SystemTime {
            year: u16,
            month: u16,
            day_of_week: u16,
            day: u16,
            hour: u16,
            minute: u16,
            second: u16,
            milliseconds: u16,
        }
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetLocalTime(out: *mut SystemTime);
        }
        // SAFETY: `GetLocalTime` fills the struct it is given and cannot fail.
        let now = unsafe {
            let mut now: SystemTime = std::mem::zeroed();
            GetLocalTime(&mut now);
            now
        };
        CivilDate::new(now.year as i32, now.month as u8, now.day as u8)
    }
    #[cfg(not(any(unix, windows)))]
    {
        None
    }
}
