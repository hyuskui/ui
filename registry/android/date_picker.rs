use std::rc::Rc;

use gpui::{
    div, point, prelude::*, px, App, ElementId, FontWeight, ScrollEvent, ScrollHandle, ScrollSource, SharedString,
    TouchPhase, Window,
};

use crate::android::dialog::{dialog_actions, DialogSurface};
use crate::android::kit::{colors, symbols, text, TypeScale};
use crate::android::top_app_bar::icon_button;
use crate::icons::icon;
use crate::ui::calendar::days_in_month;

pub use crate::ui::calendar::CivilDate;

type ConfirmHandler = Rc<dyn Fn(&CivilDate, &mut Window, &mut App)>;
type Handler = Rc<dyn Fn(&mut Window, &mut App)>;
type Selectable = Rc<dyn Fn(CivilDate) -> bool>;

const WEEKDAYS: [&str; 7] = ["S", "M", "T", "W", "T", "F", "S"];
const WEEKDAY_NAMES: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
/// A month always takes six rows, so the dialog keeps its height from month to month.
const ROWS: usize = 6;
const CELL: f32 = 48.0;
const YEAR_ROW: f32 = 52.0;
/// How far a finger swipes across the month before it turns the page.
const SWIPE: f32 = 56.0;

struct PickerState {
    was_open: bool,
    /// The first day of the month on screen.
    month: CivilDate,
    pending: Option<CivilDate>,
    years: bool,
    year_scroll: ScrollHandle,
    /// Horizontal travel of the finger swiping the month, or `None` when no swipe is going on.
    swipe: Option<f32>,
}

/// A modal date picker: the chosen date as a headline, a month grid with today outlined, arrows
/// and a swipe to change month, and a year list behind the month's name. Nothing changes until
/// OK; Cancel, a tap outside and Back call `on_dismiss`. The parent owns `open` and `selected`.
///
/// It has no keyboard entry mode yet: the Android set has no text field.
#[derive(IntoElement)]
pub struct DatePicker {
    id: ElementId,
    open: bool,
    title: SharedString,
    selected: Option<CivilDate>,
    today: Option<CivilDate>,
    years: (i32, i32),
    selectable: Option<Selectable>,
    on_confirm: Option<ConfirmHandler>,
    on_dismiss: Option<Handler>,
}

impl DatePicker {
    pub fn new(id: impl Into<ElementId>, open: bool) -> Self {
        Self {
            id: id.into(),
            open,
            title: "Select date".into(),
            selected: None,
            today: None,
            years: (1900, 2100),
            selectable: None,
            on_confirm: None,
            on_dismiss: None,
        }
    }

    /// The line above the date, such as "Snooze until". "Select date" by default.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// The date it opens on.
    pub fn selected(mut self, selected: Option<CivilDate>) -> Self {
        self.selected = selected;
        self
    }

    /// The day to outline as today. The device's date by default; set it for a fixed screenshot.
    pub fn today(mut self, today: CivilDate) -> Self {
        self.today = Some(today);
        self
    }

    /// The first and last years the year list offers. 1900 to 2100 by default.
    pub fn year_range(mut self, first: i32, last: i32) -> Self {
        self.years = (first.min(last), first.max(last));
        self
    }

    /// Only days this returns true for can be picked; the rest are greyed out. For example, no
    /// days before today when snoozing.
    pub fn selectable(mut self, test: impl Fn(CivilDate) -> bool + 'static) -> Self {
        self.selectable = Some(Rc::new(test));
        self
    }

    /// Runs on OK with the chosen date. The picker doesn't close itself: set `open` to false.
    pub fn on_confirm(mut self, handler: impl Fn(&CivilDate, &mut Window, &mut App) + 'static) -> Self {
        self.on_confirm = Some(Rc::new(handler));
        self
    }

    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }
}

/// "Thu, Dec 17".
pub fn short_date(date: CivilDate) -> String {
    format!("{}, {} {}", WEEKDAY_NAMES[date.weekday().index()], &date.month_name()[..3], date.day)
}

impl RenderOnce for DatePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = self.today.unwrap_or_else(CivilDate::today);
        let open = self.open;
        let selected = self.selected;
        let (first_year, last_year) = self.years;
        let state = window.use_keyed_state((self.id.clone(), "picker"), cx, |_, _| PickerState {
            was_open: false,
            month: today.first_of_month(),
            pending: None,
            years: false,
            year_scroll: ScrollHandle::new(),
            swipe: None,
        });
        // Each time it opens, it starts again from the parent's date.
        state.update(cx, |state, _| {
            if open && !state.was_open {
                state.month = selected.unwrap_or(today).first_of_month();
                state.pending = selected;
                state.years = false;
                state.swipe = None;
            }
            state.was_open = open;
        });
        let (month, pending, years, year_scroll) = {
            let state = state.read(cx);
            (state.month, state.pending, state.years, state.year_scroll.clone())
        };

        let c = colors(cx);
        let selectable = self.selectable.clone();
        let can_pick = move |day: CivilDate| selectable.as_ref().is_none_or(|test| test(day));

        let header = div()
            .pt(px(16.0))
            .pl(px(24.0))
            .pr(px(12.0))
            .pb(px(12.0))
            .flex()
            .flex_col()
            .gap(px(32.0))
            .child(div().type_scale(text::LABEL_LARGE).font_weight(FontWeight::MEDIUM).text_color(c.on_surface_variant).child(self.title))
            .child(
                div()
                    .type_scale(text::HEADLINE_LARGE)
                    .text_color(c.on_surface)
                    .child(pending.map_or_else(|| "Select date".to_string(), short_date)),
            );

        let toggle_years = state.clone();
        let month_button = div()
            .id("month-button")
            .h(px(40.0))
            .pl(px(12.0))
            .pr(px(4.0))
            .rounded_full()
            .flex()
            .items_center()
            .gap(px(4.0))
            .cursor_pointer()
            .hover(|s| s.bg(c.on_surface_variant.opacity(0.08)))
            .active(|s| s.bg(c.on_surface_variant.opacity(0.10)))
            .type_scale(text::LABEL_LARGE)
            .font_weight(FontWeight::MEDIUM)
            .text_color(c.on_surface_variant)
            .child(format!("{} {}", month.month_name(), month.year))
            .child(icon(symbols::ARROW_DROP_DOWN).size(px(18.0)).text_color(c.on_surface_variant))
            .on_click(move |_, window, cx| {
                toggle_years.update(cx, |state, _| {
                    state.years = !state.years;
                    if state.years {
                        // Open the list on the shown year's row, with a row above it.
                        let row = (state.month.year - first_year).max(0) / 3;
                        state.year_scroll.set_offset(point(px(0.0), px(-((row as f32 - 1.0).max(0.0) * YEAR_ROW))));
                    }
                });
                window.refresh();
            });

        let turn = |delta: i32| {
            let state = state.clone();
            move |window: &mut Window, cx: &mut App| {
                state.update(cx, |state, _| state.month = state.month.add_months(delta));
                window.refresh();
            }
        };
        let controls = div()
            .h(px(56.0))
            .pl(px(12.0))
            .pr(px(4.0))
            .flex()
            .items_center()
            .child(month_button)
            .child(div().flex_1())
            .when(!years, |this| {
                this.child(icon_button("previous-month", symbols::CHEVRON_LEFT, c.on_surface_variant, turn(-1)))
                    .child(icon_button("next-month", symbols::CHEVRON_RIGHT, c.on_surface_variant, turn(1)))
            });

        let body = if years {
            let rows = (last_year - first_year) / 3 + 1;
            div()
                .id("years")
                .h(px(CELL * (ROWS + 1) as f32))
                .overflow_y_scroll()
                .track_scroll(&year_scroll)
                .px(px(12.0))
                .children((0..rows).map(|row| {
                    div().h(px(YEAR_ROW)).flex().items_center().justify_around().children((0..3).filter_map(|col| {
                        let year = first_year + row * 3 + col;
                        (year <= last_year).then(|| {
                            let current = year == month.year;
                            let pick = state.clone();
                            div()
                                .id(("year", year as usize))
                                .w(px(72.0))
                                .h(px(36.0))
                                .rounded_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .type_scale(text::BODY_LARGE)
                                .when(current, |this| this.bg(c.primary).text_color(c.on_primary))
                                .when(!current, |this| {
                                    this.text_color(if year == today.year { c.primary } else { c.on_surface_variant })
                                        .hover(|s| s.bg(c.on_surface_variant.opacity(0.08)))
                                        .active(|s| s.bg(c.on_surface_variant.opacity(0.10)))
                                })
                                .child(year.to_string())
                                .on_click(move |_, window, cx| {
                                    pick.update(cx, |state, _| {
                                        state.month = CivilDate { year, month: state.month.month, day: 1 };
                                        state.years = false;
                                    });
                                    window.refresh();
                                })
                        })
                    }))
                }))
                .into_any_element()
        } else {
            let first = month.first_of_month();
            let lead = first.weekday().index();
            let count = days_in_month(month.year, month.month) as usize;
            let weekdays = div().h(px(CELL)).flex().children(WEEKDAYS.iter().map(|day| {
                div()
                    .w(px(CELL))
                    .flex()
                    .items_center()
                    .justify_center()
                    .type_scale(text::BODY_LARGE)
                    .text_color(c.on_surface)
                    .child(*day)
            }));
            let grid = (0..ROWS).map(|row| {
                div().h(px(CELL)).flex().children((0..7).map(|col| {
                    let slot = row * 7 + col;
                    let cell = div().w(px(CELL)).h(px(CELL)).flex().items_center().justify_center();
                    if slot < lead || slot >= lead + count {
                        return cell.into_any_element();
                    }
                    let day = CivilDate { year: month.year, month: month.month, day: (slot - lead + 1) as u8 };
                    let chosen = pending == Some(day);
                    let enabled = can_pick(day);
                    let is_today = day == today;
                    let pick = state.clone();
                    cell.child(
                        div()
                            .id(("day", slot))
                            .size(px(40.0))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .type_scale(text::BODY_LARGE)
                            .when(chosen, |this| this.bg(c.primary).text_color(c.on_primary))
                            .when(!chosen, |this| {
                                this.text_color(if is_today { c.primary } else { c.on_surface })
                                    .when(is_today, |this| this.border_1().border_color(c.primary))
                            })
                            .when(!enabled, |this| this.opacity(0.38))
                            .when(enabled && !chosen, |this| {
                                this.cursor_pointer()
                                    .hover(|s| s.bg(c.on_surface_variant.opacity(0.08)))
                                    .active(|s| s.bg(c.on_surface_variant.opacity(0.10)))
                            })
                            .child(day.day.to_string())
                            .when(enabled, |this| {
                                this.on_click(move |_, window, cx| {
                                    pick.update(cx, |state, _| state.pending = Some(day));
                                    window.refresh();
                                })
                            }),
                    )
                    .into_any_element()
                }))
            });

            // A sideways swipe across the month turns to the next or previous one.
            let swipe = state.clone();
            let on_swipe = move |event: &ScrollEvent, window: &mut Window, cx: &mut App| {
                if event.source != ScrollSource::Touch {
                    return;
                }
                let delta = event.delta.pixel_delta(px(20.0));
                let (dx, dy) = (delta.x.as_f32(), delta.y.as_f32());
                let turned = swipe.update(cx, |state, _| {
                    if event.touch_phase == TouchPhase::Started {
                        state.swipe = Some(0.0);
                    }
                    let Some(travel) = state.swipe.as_mut() else {
                        return None;
                    };
                    if dy.abs() > dx.abs() && travel.abs() < 1.0 {
                        state.swipe = None;
                        return None;
                    }
                    *travel += dx;
                    let travel = *travel;
                    if matches!(event.touch_phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                        state.swipe = None;
                        if event.touch_phase == TouchPhase::Ended && travel.abs() > SWIPE {
                            // Content moves with the finger: a swipe left shows the next month.
                            let delta = if travel < 0.0 { 1 } else { -1 };
                            state.month = state.month.add_months(delta);
                            return Some(true);
                        }
                    }
                    Some(false)
                });
                if let Some(turned) = turned {
                    cx.stop_propagation();
                    if turned {
                        window.refresh();
                    }
                }
            };
            div()
                .id("month")
                .px(px(12.0))
                .on_scroll(on_swipe)
                .child(weekdays)
                .children(grid)
                .into_any_element()
        };

        let confirm = self.on_confirm.clone();
        let dismiss = self.on_dismiss.clone();
        let cancel = dismiss.clone();
        let ok_state = state.clone();
        let surface = DialogSurface::new(self.id, open).width(px(360.0));
        let surface = match dismiss {
            Some(dismiss) => surface.on_dismiss(move |window, cx| dismiss(window, cx)),
            None => surface,
        };
        surface
            .child(header)
            .child(div().h(px(1.0)).bg(c.outline_variant))
            .child(controls)
            .child(body)
            .child(dialog_actions([
                (
                    SharedString::from("Cancel"),
                    Rc::new(move |window: &mut Window, cx: &mut App| {
                        if let Some(cancel) = &cancel {
                            cancel(window, cx);
                        }
                    }) as Handler,
                ),
                (
                    SharedString::from("OK"),
                    Rc::new(move |window: &mut Window, cx: &mut App| {
                        let pending = ok_state.read(cx).pending;
                        if let (Some(confirm), Some(date)) = (&confirm, pending) {
                            confirm(&date, window, cx);
                        }
                    }) as Handler,
                ),
            ]
            .map(|(label, handler)| (label, move |window: &mut Window, cx: &mut App| handler(window, cx)))))
    }
}
