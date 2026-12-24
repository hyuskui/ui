use std::rc::Rc;

use gpui::{
    canvas, div, point, prelude::*, px, App, Bounds, ElementId, Entity, FontWeight, HitboxBehavior, PathBuilder,
    Pixels, Point, SharedString, Window,
};

use crate::android::dialog::{dialog_actions, DialogSurface};
use crate::android::kit::{colors, listen_for_drag, Colors, text, DragInput, DragPhase, DragState, TypeScale};

type ConfirmHandler = Rc<dyn Fn(&(u8, u8), &mut Window, &mut App)>;
type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

const DIAL: f32 = 256.0;
/// The ring the hours (and minutes) sit on, and the inner ring of a 24-hour dial.
const OUTER: f32 = 102.0;
const INNER: f32 = 74.0;
const HANDLE: f32 = 48.0;

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Hour,
    Minute,
}

struct TimeState {
    was_open: bool,
    hour: u8,
    minute: u8,
    part: Part,
    dial: Option<Bounds<Pixels>>,
}

/// A modal time picker with a clock dial: drag the hand or tap a number to set the hour, and it
/// moves on to the minutes. Tap the hour or minute above the dial to go back to it. With 12-hour
/// time an AM/PM switch sits beside them; a 24-hour dial puts 12 to 23 on an inner ring.
/// Nothing changes until OK; Cancel, a tap outside and Back call `on_dismiss`. The parent owns
/// `open` and the time.
///
/// It has no keyboard entry mode yet: the Android set has no text field.
#[derive(IntoElement)]
pub struct TimePicker {
    id: ElementId,
    open: bool,
    title: SharedString,
    time: (u8, u8),
    twenty_four_hour: bool,
    on_confirm: Option<ConfirmHandler>,
    on_dismiss: Option<Handler>,
    haptics: bool,
}

impl TimePicker {
    pub fn new(id: impl Into<ElementId>, open: bool) -> Self {
        Self {
            id: id.into(),
            open,
            title: "Select time".into(),
            time: (12, 0),
            twenty_four_hour: false,
            on_confirm: None,
            on_dismiss: None,
            haptics: true,
        }
    }

    /// The line at the top. "Select time" by default.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// The time it opens on: an hour from 0 to 23 and a minute.
    pub fn time(mut self, hour: u8, minute: u8) -> Self {
        self.time = (hour.min(23), minute.min(59));
        self
    }

    /// A 24-hour dial without AM and PM, as the phone's settings choose.
    pub fn twenty_four_hour(mut self, on: bool) -> Self {
        self.twenty_four_hour = on;
        self
    }

    /// Runs on OK with the hour (0 to 23) and minute. The picker doesn't close itself.
    pub fn on_confirm(mut self, handler: impl Fn(&(u8, u8), &mut Window, &mut App) + 'static) -> Self {
        self.on_confirm = Some(Rc::new(handler));
        self
    }

    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }

    /// Ticks as the hand moves onto another number, like Android's clock dial, through
    /// `crate::ui::haptics`. On by default.
    pub fn haptics(mut self, haptics: bool) -> Self {
        self.haptics = haptics;
        self
    }
}

/// "7:05 PM", or "19:05" in 24-hour time.
pub fn format_time(hour: u8, minute: u8, twenty_four_hour: bool) -> String {
    if twenty_four_hour {
        format!("{hour:02}:{minute:02}")
    } else {
        let shown = if hour % 12 == 0 { 12 } else { hour % 12 };
        format!("{shown}:{minute:02} {}", if hour < 12 { "AM" } else { "PM" })
    }
}

/// Where a number sits on the dial: `step` of 12 steps clockwise from the top, `radius` out.
fn on_ring(step: f32, radius: f32) -> Point<f32> {
    let angle = step / 12.0 * std::f32::consts::TAU;
    point(DIAL / 2.0 + radius * angle.sin(), DIAL / 2.0 - radius * angle.cos())
}

/// Sets the hour or minute under `position` (window coordinates) on a dial at `bounds`, with a
/// tick when it changes.
fn pick(state: &Entity<TimeState>, position: Point<Pixels>, twenty_four_hour: bool, haptics: bool, cx: &mut App) {
    let changed = state.update(cx, |state, _| {
        let Some(dial) = state.dial else {
            return false;
        };
        let before = (state.hour, state.minute);
        let center = dial.center();
        let (dx, dy) = ((position.x - center.x).as_f32(), (position.y - center.y).as_f32());
        // Clockwise from the top, 0 to 1.
        let turn = (dx.atan2(-dy) / std::f32::consts::TAU).rem_euclid(1.0);
        match state.part {
            Part::Hour => {
                let step = ((turn * 12.0).round() as u8) % 12;
                state.hour = if twenty_four_hour {
                    let inner = dx.hypot(dy) < (OUTER + INNER) / 2.0;
                    if inner { step + 12 } else { step }
                } else {
                    step + if state.hour >= 12 { 12 } else { 0 }
                };
            }
            Part::Minute => state.minute = ((turn * 60.0).round() as u8) % 60,
        }
        (state.hour, state.minute) != before
    });
    if changed && haptics {
        crate::ui::haptics::selection(cx);
    }
}

impl RenderOnce for TimePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let open = self.open;
        let (start_hour, start_minute) = self.time;
        let h24 = self.twenty_four_hour;
        let haptics = self.haptics;
        let state = window.use_keyed_state((self.id.clone(), "time"), cx, |_, _| TimeState {
            was_open: false,
            hour: start_hour,
            minute: start_minute,
            part: Part::Hour,
            dial: None,
        });
        state.update(cx, |state, _| {
            if open && !state.was_open {
                state.hour = start_hour;
                state.minute = start_minute;
                state.part = Part::Hour;
            }
            state.was_open = open;
        });
        let (hour, minute, part) = {
            let state = state.read(cx);
            (state.hour, state.minute, state.part)
        };
        let drag = window.use_keyed_state((self.id.clone(), "drag"), cx, |_, _| DragState::default());
        let c = colors(cx);

        let field = |id: &'static str, value: String, which: Part| {
            let chosen = part == which;
            let state = state.clone();
            div()
                .id(id)
                .w(px(if h24 { 114.0 } else { 96.0 }))
                .h(px(80.0))
                .rounded(px(8.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .type_scale(text::DISPLAY_LARGE)
                .when(chosen, |this| this.bg(c.primary_container).text_color(c.on_primary_container))
                .when(!chosen, |this| {
                    this.bg(c.surface_container_highest)
                        .text_color(c.on_surface)
                        .hover(|s| s.bg(Colors::layered(c.surface_container_highest, c.on_surface, 0.08)))
                })
                .child(value)
                .on_click(move |_, window, cx| {
                    state.update(cx, |state, _| state.part = which);
                    window.refresh();
                })
        };
        let shown_hour = if h24 { hour } else if hour % 12 == 0 { 12 } else { hour % 12 };
        let period = |label: &'static str, pm: bool| {
            let chosen = (hour >= 12) == pm;
            let state = state.clone();
            div()
                .id(label)
                .flex_1()
                .w_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .type_scale(text::TITLE_MEDIUM)
                .font_weight(FontWeight::MEDIUM)
                .when(chosen, |this| this.bg(c.secondary_container).text_color(c.on_secondary_container))
                .when(!chosen, |this| this.text_color(c.on_surface_variant).hover(|s| s.bg(c.on_surface_variant.opacity(0.08))))
                .child(label)
                .on_click(move |_, window, cx| {
                    state.update(cx, |state, _| {
                        if (state.hour >= 12) != pm {
                            state.hour = (state.hour + 12) % 24;
                        }
                    });
                    window.refresh();
                })
        };
        let fields = div()
            .flex()
            .items_center()
            .child(field("hour", format!("{shown_hour:02}"), Part::Hour))
            .child(
                div()
                    .w(px(24.0))
                    .flex()
                    .justify_center()
                    .type_scale(text::DISPLAY_LARGE)
                    .text_color(c.on_surface)
                    .child(":"),
            )
            .child(field("minute", format!("{minute:02}"), Part::Minute))
            .when(!h24, |this| {
                this.child(
                    div()
                        .ml(px(12.0))
                        .w(px(52.0))
                        .h(px(80.0))
                        .rounded(px(8.0))
                        .border_1()
                        .border_color(c.outline)
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .child(period("AM", false))
                        .child(div().h(px(1.0)).w_full().bg(c.outline))
                        .child(period("PM", true)),
                )
            });

        // The numbers: hours on one ring (two for 24-hour time), or minutes in fives.
        let labels: Vec<(String, f32, f32, bool)> = match part {
            Part::Hour if h24 => (0..24u8)
                .map(|h| {
                    let radius = if h >= 12 { INNER } else { OUTER };
                    (format!("{h:02}"), (h % 12) as f32, radius, h == hour)
                })
                .collect(),
            Part::Hour => (1..=12u8).map(|h| (h.to_string(), (h % 12) as f32, OUTER, h == shown_hour)).collect(),
            Part::Minute => (0..12u8)
                .map(|i| (format!("{:02}", i * 5), i as f32, OUTER, minute == i * 5))
                .collect(),
        };
        let (hand_step, hand_radius) = match part {
            Part::Hour => ((hour % 12) as f32, if h24 && hour >= 12 { INNER } else { OUTER }),
            Part::Minute => (minute as f32 / 5.0, OUTER),
        };
        let hand = on_ring(hand_step, hand_radius);
        let hand_color = c.primary;

        let face_state = state.clone();
        let release_state = state.clone();
        let face = canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |bounds, hitbox, window, cx| {
                face_state.update(cx, |state, _| state.dial = Some(bounds));
                // The hand: a line from the center dot to the handle.
                let origin = bounds.origin;
                let center = point(origin.x + px(DIAL / 2.0), origin.y + px(DIAL / 2.0));
                let tip = point(origin.x + px(hand.x), origin.y + px(hand.y));
                let mut line = PathBuilder::stroke(px(2.0));
                line.move_to(center);
                line.line_to(tip);
                if let Ok(path) = line.build() {
                    window.paint_path(path, hand_color);
                }
                let state = face_state.clone();
                let release = release_state.clone();
                listen_for_drag(
                    hitbox,
                    Vec::new(),
                    DragInput::TouchAndMouse,
                    drag.clone(),
                    move |update, window, cx| {
                        pick(&state, update.position, h24, haptics, cx);
                        if update.phase == DragPhase::End {
                            release.update(cx, |state, _| state.part = Part::Minute);
                        }
                        window.refresh();
                    },
                    window,
                );
            },
        )
        .absolute()
        .inset_0();

        let click_state = state.clone();
        let dial = div()
            .id("dial")
            .relative()
            .size(px(DIAL))
            .rounded_full()
            .bg(c.surface_container_highest)
            .cursor_pointer()
            .child(face)
            // The handle, its center dot, then the numbers over them.
            .child(
                div()
                    .absolute()
                    .left(px(hand.x - HANDLE / 2.0))
                    .top(px(hand.y - HANDLE / 2.0))
                    .size(px(HANDLE))
                    .rounded_full()
                    .bg(c.primary),
            )
            .child(div().absolute().left(px(DIAL / 2.0 - 4.0)).top(px(DIAL / 2.0 - 4.0)).size(px(8.0)).rounded_full().bg(c.primary))
            .children(labels.into_iter().map(|(label, step, radius, on)| {
                let at = on_ring(step, radius);
                let size = 40.0;
                div()
                    .absolute()
                    .left(px(at.x - size / 2.0))
                    .top(px(at.y - size / 2.0))
                    .size(px(size))
                    .flex()
                    .items_center()
                    .justify_center()
                    .type_scale(if radius == INNER { text::BODY_MEDIUM } else { text::BODY_LARGE })
                    .text_color(if on { c.on_primary } else if radius == INNER { c.on_surface_variant } else { c.on_surface })
                    .child(label)
            }))
            // A mouse click without a drag sets the value too, and a released hour moves on.
            .on_mouse_down(gpui::MouseButton::Left, move |event, window, cx| {
                pick(&click_state, event.position, h24, haptics, cx);
                window.refresh();
            })
            .on_mouse_up(gpui::MouseButton::Left, {
                let state = state.clone();
                move |_, window, cx| {
                    state.update(cx, |state, _| state.part = Part::Minute);
                    window.refresh();
                }
            });

        let confirm = self.on_confirm.clone();
        let dismiss = self.on_dismiss.clone();
        let cancel = dismiss.clone();
        let ok_state = state.clone();
        let surface = DialogSurface::new(self.id, open).width(px(if h24 { 300.0 } else { 328.0 }));
        let surface = match dismiss {
            Some(dismiss) => surface.on_dismiss(move |window, cx| dismiss(window, cx)),
            None => surface,
        };
        let cancel: Handler = Rc::new(move |window: &mut Window, cx: &mut App| {
            if let Some(cancel) = &cancel {
                cancel(window, cx);
            }
        });
        let ok: Handler = Rc::new(move |window: &mut Window, cx: &mut App| {
            let time = {
                let state = ok_state.read(cx);
                (state.hour, state.minute)
            };
            if let Some(confirm) = &confirm {
                confirm(&time, window, cx);
            }
        });
        surface
            .child(
                div()
                    .pt(px(24.0))
                    .px(px(24.0))
                    .flex()
                    .flex_col()
                    .gap(px(20.0))
                    .child(div().type_scale(text::LABEL_MEDIUM).font_weight(FontWeight::MEDIUM).text_color(c.on_surface_variant).child(self.title))
                    .child(fields)
                    .child(div().pt(px(16.0)).flex().justify_center().child(dial)),
            )
            .child(dialog_actions(
                [("Cancel".into(), cancel), ("OK".into(), ok)]
                    .map(|(label, handler): (SharedString, Handler)| (label, move |w: &mut Window, cx: &mut App| handler(w, cx))),
            ))
    }
}
