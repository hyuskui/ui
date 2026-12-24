use std::{rc::Rc, time::Duration};

use gpui::{
    canvas, div, point, prelude::*, px, AnyElement, App, BoxShadow, ElementId, ScrollEvent, ScrollSource,
    SharedString, TouchPhase, Window, HitboxBehavior
};

use crate::android::kit::{
    clock, colors, group_corners, listen_for_drag, shape, text, text_button, DragInput, DragPhase, DragState, Motion,
    TypeScale, SPRING,
};
use crate::android::list::{GroupRow, ListItem};
use crate::icons::icon;

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Let go past this share of the row's width, or flick faster than [`FLING`], and the row goes.
const THRESHOLD: f32 = 0.4;
const FLING: f32 = 900.0;

#[derive(Default)]
struct Pan {
    active: bool,
    ignored: bool,
    /// This gesture swiped the row, so its leftover scroll (a fling's momentum) stays here rather
    /// than scrolling the page.
    claimed: bool,
    from: f32,
    moved: f32,
    /// When the gesture's first event came.
    start: Option<Duration>,
    last: Option<Duration>,
    velocity: f32,
}

#[derive(Default)]
struct SwipeState {
    offset: Option<Motion>,
    width: f32,
    pan: Pan,
    mouse_from: f32,
    /// The row has been let go past the threshold and is sliding out.
    leaving: bool,
    told: bool,
    /// The drag is past the threshold, so letting go dismisses.
    past: bool,
}

impl SwipeState {
    fn offset(&mut self) -> &mut Motion {
        self.offset.get_or_insert_with(|| Motion::new(0.0))
    }

    /// Moves the row with the finger. Returns true when the drag passes the threshold of a row
    /// that can be dismissed and false when it backs out, for the haptic; None otherwise.
    fn follow(&mut self, offset: f32, velocity: f32, dismissible: bool) -> Option<bool> {
        // Only leftward; to the right the row barely moves.
        let offset = if offset > 0.0 { offset.powf(0.5) } else { offset };
        self.offset().follow(offset, velocity);
        let past = dismissible && offset < -self.width.max(1.0) * THRESHOLD;
        let crossed = (past != self.past).then_some(past);
        self.past = past;
        crossed
    }

    /// Lets go of the row: it leaves if it went far or fast enough and can be dismissed, and
    /// springs back otherwise.
    fn release(&mut self, velocity: f32, dismissible: bool) {
        let width = self.width.max(1.0);
        let value = self.offset().value();
        self.past = false;
        let go = dismissible && (velocity < -FLING || (value < -width * THRESHOLD && velocity < FLING));
        self.leaving = go;
        let target = if go { -width } else { 0.0 };
        let offset = self.offset();
        offset.animate_with(target, SPRING);
        offset.release(target, velocity);
    }
}

/// A list row that pulls an action out from its trailing edge as it is swiped left. Let go far
/// enough and the row slides away and `on_dismiss` runs: remove the row there, and offer Undo in a
/// [`Snackbar`]. If the row stays, it slides back. Vertical swipes still scroll the page. Put it in
/// an `android::list::ListGroup`, and give each row an id that stays with its item (not its
/// position), so the next row doesn't take over its swipe.
pub struct SwipeToDismiss {
    id: ElementId,
    item: ListItem,
    action_icon: &'static [u8],
    on_dismiss: Option<Handler>,
    haptics: bool,
}

impl SwipeToDismiss {
    /// `action_icon` shows in the pill the swipe reveals, such as `symbols::ARCHIVE`.
    pub fn new(id: impl Into<ElementId>, item: ListItem, action_icon: &'static [u8]) -> Self {
        Self { id: id.into(), item, action_icon, on_dismiss: None, haptics: true }
    }

    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }

    /// Plays Android's gesture threshold haptic as the swipe passes the point where letting go
    /// dismisses, and again if it backs out, through `crate::ui::haptics`. On by default.
    pub fn haptics(mut self, haptics: bool) -> Self {
        self.haptics = haptics;
        self
    }
}

impl GroupRow for SwipeToDismiss {
    fn into_group_row(self, index: usize, count: usize) -> AnyElement {
        SwipeRowElement { row: self, index, count }.into_any_element()
    }
}

#[derive(IntoElement)]
struct SwipeRowElement {
    row: SwipeToDismiss,
    index: usize,
    count: usize,
}

impl RenderOnce for SwipeRowElement {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let SwipeToDismiss { id, item, action_icon, on_dismiss, haptics } = self.row;
        let tap = move |crossed: Option<bool>, cx: &mut App| {
            if let Some(crossed) = crossed.filter(|_| haptics) {
                crate::ui::haptics::threshold(crossed, cx);
            }
        };
        let state = window.use_keyed_state(id.clone(), cx, |_, _| SwipeState::default());
        let drag = window.use_keyed_state((id.clone(), "drag"), cx, |_, _| DragState::default());
        let now = clock(cx);
        let (offset, moving, gone) = state.update(cx, |state, _| {
            let moving = state.offset().tick(now);
            let value = state.offset().value();
            let gone = state.leaving && !moving && !state.told;
            if gone {
                state.told = true;
            }
            (value, moving, gone)
        });
        if moving {
            window.request_animation_frame();
        }
        let dismissible = on_dismiss.is_some();
        if gone {
            let handler = on_dismiss.clone();
            let reset = state.clone();
            window.defer(cx, move |window, cx| {
                if let Some(handler) = handler {
                    handler(window, cx);
                }
                // A removed row takes this state with it; a row that stays comes back.
                reset.update(cx, |state, _| {
                    state.leaving = false;
                    state.told = false;
                    state.offset().jump(0.0);
                });
                window.refresh();
            });
        }

        let c = colors(cx);
        let corners = group_corners(self.index, self.count, shape::ROW_RADIUS);
        let pressed = group_corners(self.index, self.count, shape::ROW_PRESSED_RADIUS);
        let pulled = (-offset - shape::ROW_GAP).max(0.0);

        let pan_state = state.clone();
        let on_pan = move |event: &ScrollEvent, window: &mut Window, cx: &mut App| {
            let delta = event.delta.pixel_delta(px(20.0));
            let (dx, dy) = (delta.x.as_f32(), delta.y.as_f32());
            let now = clock(cx);
            let handled = pan_state.update(cx, |state, cx| {
                if event.touch_phase == TouchPhase::Started {
                    let from = state.offset().value();
                    state.pan = Pan { from, ..Default::default() };
                }
                if state.leaving || state.pan.ignored {
                    return state.pan.claimed && event.source == ScrollSource::Touch;
                }
                let pan = &mut state.pan;
                if !pan.active {
                    // A mouse wheel has no phases and never swipes the row.
                    let phased = event.source == ScrollSource::Touch || event.touch_phase == TouchPhase::Started;
                    if !phased || dx.abs() + dy.abs() < 0.5 {
                        return false;
                    }
                    if dy.abs() > dx.abs() {
                        pan.ignored = true;
                        return false;
                    }
                    pan.active = true;
                    pan.claimed = true;
                }
                let pan = &mut state.pan;
                pan.moved += dx;
                let start = *pan.start.get_or_insert(now);
                let ending = matches!(event.touch_phase, TouchPhase::Ended | TouchPhase::Cancelled);
                if dx.abs() > 0.5 {
                    if let Some(last) = pan.last {
                        let dt = now.saturating_sub(last).as_secs_f32();
                        if dt > 0.004 {
                            pan.velocity = dx / dt;
                        }
                    }
                    pan.last = Some(now);
                } else if ending && pan.last.is_some_and(|last| now.saturating_sub(last).as_secs_f32() > 0.05) {
                    // The finger rested before lifting: no fling.
                    pan.velocity = 0.0;
                }
                if ending {
                    // A quick flick may arrive as just a start and an end, with no sample between:
                    // its average speed is the best estimate.
                    let elapsed = now.saturating_sub(start).as_secs_f32();
                    if elapsed > 0.004 && elapsed < 0.25 {
                        let average = pan.moved / elapsed;
                        if average.abs() > pan.velocity.abs() {
                            pan.velocity = average;
                        }
                    }
                }
                let (from, moved, velocity) = (pan.from, pan.moved, pan.velocity);
                if ending {
                    state.pan = Pan { ignored: true, claimed: true, ..Default::default() };
                    // A gesture the system took away puts the row back.
                    let dismissible = dismissible && event.touch_phase == TouchPhase::Ended;
                    state.release(velocity, dismissible);
                } else {
                    tap(state.follow(from + moved, velocity, dismissible), cx);
                }
                true
            });
            if handled {
                cx.stop_propagation();
                window.refresh();
            }
        };

        let drag_state = state.clone();
        let mouse_drag = canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |bounds, hitbox, window, cx| {
                drag_state.update(cx, |state, _| state.width = bounds.size.width.as_f32());
                let drag_state = drag_state.clone();
                listen_for_drag(
                    hitbox,
                    Vec::new(),
                    DragInput::Mouse,
                    drag,
                    move |update, window, cx| {
                        let dx = update.offset.x.as_f32();
                        drag_state.update(cx, |state, cx| {
                            if state.leaving {
                                return;
                            }
                            match update.phase {
                                DragPhase::Start => {
                                    state.mouse_from = state.offset().value();
                                    tap(state.follow(state.mouse_from + dx, 0.0, dismissible), cx);
                                }
                                DragPhase::Move => {
                                    tap(state.follow(state.mouse_from + dx, update.velocity.x, dismissible), cx)
                                }
                                DragPhase::End => state.release(update.velocity.x, dismissible),
                            }
                        });
                        window.refresh();
                    },
                    window,
                );
            },
        )
        .absolute()
        .inset_0();

        div()
            .id(id)
            .relative()
            .w_full()
            .overflow_hidden()
            .on_scroll(on_pan)
            .child(
                // The action, pulled out from the trailing edge as a pill.
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .right_0()
                    .w(px(pulled))
                    .rounded_full()
                    .bg(c.primary)
                    .overflow_hidden()
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(pulled > 32.0, |this| {
                        this.child(icon(action_icon).size(px(24.0)).text_color(c.on_primary))
                    }),
            )
            .child(div().relative().left(px(offset)).w_full().child(item.render_with_corners(corners, pressed, cx)))
            .child(mouse_drag)
    }
}

/// A short message at the bottom of the screen with an optional action, such as Undo after a row
/// is archived. Place it 16dp above the navigation bar; the parent decides when it goes away.
#[derive(IntoElement)]
pub struct Snackbar {
    message: SharedString,
    action: Option<(SharedString, Handler)>,
}

impl Snackbar {
    pub fn new(message: impl Into<SharedString>) -> Self {
        Self { message: message.into(), action: None }
    }

    pub fn action(mut self, label: impl Into<SharedString>, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.action = Some((label.into(), Rc::new(handler)));
        self
    }
}

impl RenderOnce for Snackbar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(cx);
        div()
            .id("snackbar")
            // Taps and swipes on it don't reach the list underneath.
            .occlude()
            .w_full()
            .min_h(px(48.0))
            .pl(px(16.0))
            .pr(px(8.0))
            .flex()
            .items_center()
            .gap(px(4.0))
            .rounded(px(4.0))
            .bg(c.inverse_surface)
            .font_family(text::FONT)
            .shadow(vec![
                BoxShadow {
                    color: gpui::black().opacity(0.3),
                    offset: point(px(0.), px(1.)),
                    blur_radius: px(3.),
                    spread_radius: px(0.),
                    inset: false,
                },
                BoxShadow {
                    color: gpui::black().opacity(0.15),
                    offset: point(px(0.), px(4.)),
                    blur_radius: px(8.),
                    spread_radius: px(3.),
                    inset: false,
                },
            ])
            .child(
                div()
                    .flex_1()
                    .py(px(14.0))
                    .type_scale(text::BODY_MEDIUM)
                    .text_color(c.inverse_on_surface)
                    .child(self.message),
            )
            .children(self.action.map(|(label, handler)| {
                text_button("snackbar-action", label, c.inverse_on_surface, move |window, cx| handler(window, cx))
            }))
    }
}
