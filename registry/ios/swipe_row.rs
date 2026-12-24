use std::{rc::Rc, time::Duration};

use gpui::{
    canvas, div, prelude::*, px, AnyElement, App, ElementId, FontWeight, Hsla, ScrollEvent, ScrollSource,
    SharedString, TouchPhase, Window, HitboxBehavior
};

use crate::icons::icon;
use crate::ios::kit::{
    clock, grouped_surface, listen_for_drag, system, text, DragInput, DragPhase, DragState, Motion, SPRING_BOUNCY,
};
use crate::theme::ActiveTheme;

type Handler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// The width each action button takes when the row is open.
const ACTION_WIDTH: f32 = 74.0;

/// A button revealed by swiping a [`SwipeRow`] to the left.
pub struct SwipeAction {
    label: SharedString,
    icon: Option<&'static [u8]>,
    color: Hsla,
    handler: Handler,
}

impl SwipeAction {
    pub fn new(
        label: impl Into<SharedString>,
        color: impl Into<Hsla>,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self { label: label.into(), icon: None, color: color.into(), handler: Rc::new(handler) }
    }

    /// A red Delete action.
    pub fn delete(handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        Self::new("Delete", system::red(), handler).icon(crate::icons::TRASH_2)
    }

    pub fn icon(mut self, icon: &'static [u8]) -> Self {
        self.icon = Some(icon);
        self
    }
}

#[derive(Default)]
struct Pan {
    /// The pan has turned out horizontal and belongs to this row.
    active: bool,
    /// The pan turned out vertical: leave it to the list.
    ignored: bool,
    /// This gesture moved the row, so its leftover scroll (a fling's momentum) stays here rather
    /// than scrolling the list.
    claimed: bool,
    from: f32,
    moved: f32,
    /// When the gesture's first event came.
    start: Option<Duration>,
    last: Option<Duration>,
    velocity: f32,
}

struct SwipeState {
    offset: Motion,
    pan: Pan,
    mouse_from: f32,
    /// The drag has pulled the actions all the way out.
    revealed: bool,
}

impl SwipeState {
    fn settle(&mut self, open_at: f32, velocity: f32) {
        let value = self.offset.value();
        let projected = value + velocity * 0.2;
        let target = if projected < open_at / 2.0 { open_at } else { 0.0 };
        self.offset.animate_with(target, SPRING_BOUNCY);
        self.offset.release(target, velocity);
    }

    /// Notes where a drag starts, so a row that's already open doesn't tap as it moves.
    fn begin(&mut self, open_at: f32) {
        self.revealed = self.offset.value() <= open_at + 0.5;
    }

    /// Moves the row with the finger. Returns true when the actions come all the way out and
    /// false when they go back in, for the haptic; None otherwise.
    fn follow(&mut self, offset: f32, open_at: f32, velocity: f32) -> Option<bool> {
        let revealed = offset <= open_at;
        let crossed = (revealed != self.revealed).then_some(revealed);
        self.revealed = revealed;
        // Past fully open, and to the right of closed, the row resists.
        let offset = if offset > 0.0 {
            offset.powf(0.6)
        } else if offset < open_at {
            open_at - (open_at - offset).powf(0.7)
        } else {
            offset
        };
        self.offset.follow(offset, velocity);
        crossed
    }
}

/// A row that slides left to reveal actions, like Mail's inbox. A horizontal swipe opens it on
/// iOS and with a trackpad, a mouse drag on the web; vertical swipes still scroll the list.
/// Tapping an open row closes it. Put a list row or any opaque content inside.
#[derive(IntoElement)]
pub struct SwipeRow {
    id: ElementId,
    content: AnyElement,
    actions: Vec<SwipeAction>,
    haptics: bool,
}

impl SwipeRow {
    pub fn new(id: impl Into<ElementId>, content: impl IntoElement) -> Self {
        Self { id: id.into(), content: content.into_any_element(), actions: Vec::new(), haptics: true }
    }

    /// Actions in order from the row's edge outward; the first sits closest to the content.
    pub fn action(mut self, action: SwipeAction) -> Self {
        self.actions.push(action);
        self
    }

    /// Plays a tap as a drag pulls the actions all the way out, through `crate::ui::haptics`. On
    /// by default.
    pub fn haptics(mut self, haptics: bool) -> Self {
        self.haptics = haptics;
        self
    }
}

impl RenderOnce for SwipeRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| SwipeState {
            offset: Motion::new(0.0),
            pan: Pan::default(),
            mouse_from: 0.0,
            revealed: false,
        });
        let drag = window.use_keyed_state((self.id.clone(), "drag"), cx, |_, _| DragState::default());
        let now = clock(cx);
        let (offset, moving) = state.update(cx, |state, _| {
            let moving = state.offset.tick(now);
            (state.offset.value(), moving)
        });
        if moving {
            window.request_animation_frame();
        }
        let open_at = -(self.actions.len() as f32) * ACTION_WIDTH;
        let haptics = self.haptics;
        let tap = move |crossed: Option<bool>, cx: &mut App| {
            if let Some(crossed) = crossed.filter(|_| haptics) {
                crate::ui::haptics::threshold(crossed, cx);
            }
        };
        let revealed = (-offset).max(0.0);
        let is_open = offset < -1.0;
        let theme = cx.theme();

        let close = {
            let state = state.clone();
            Rc::new(move |cx: &mut App| {
                state.update(cx, |state, _| state.offset.animate_to(0.0));
            })
        };

        // The actions behind the content, stretched across the revealed width.
        let count = self.actions.len().max(1) as f32;
        let actions = div().absolute().top_0().bottom_0().right_0().w(px(revealed)).flex().children(
            self.actions.into_iter().enumerate().map(|(ix, action)| {
                let close = close.clone();
                let handler = action.handler.clone();
                div()
                    .id(ix)
                    .h_full()
                    .w(px(revealed / count))
                    .overflow_hidden()
                    .bg(action.color)
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(3.0))
                    .cursor_pointer()
                    .text_color(gpui::white())
                    .children(action.icon.map(|data| icon(data).size(px(20.0)).text_color(gpui::white())))
                    .child(
                        div()
                            .text_size(px(text::SUBHEADLINE))
                            .font_weight(FontWeight::MEDIUM)
                            .child(action.label),
                    )
                    .on_click(move |_, window, cx| {
                        close(cx);
                        handler(window, cx);
                    })
            }),
        );

        let pan_state = state.clone();
        let on_pan = move |event: &ScrollEvent, window: &mut Window, cx: &mut App| {
            let delta = event.delta.pixel_delta(px(20.0));
            let (dx, dy) = (delta.x.as_f32(), delta.y.as_f32());
            let now = clock(cx);
            let handled = pan_state.update(cx, |state, cx| {
                if event.touch_phase == TouchPhase::Started {
                    state.pan = Pan { from: state.offset.value(), ..Default::default() };
                }
                let pan = &mut state.pan;
                if pan.ignored {
                    return pan.claimed && event.source == ScrollSource::Touch;
                }
                if !pan.active {
                    // A mouse wheel has no phases and never opens the row.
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
                    pan.from = state.offset.value();
                    state.begin(open_at);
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
                    state.settle(open_at, velocity);
                } else {
                    tap(state.follow(from + moved, open_at, velocity), cx);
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
            move |_, hitbox, window, _| {
                listen_for_drag(
                    hitbox,
                    Vec::new(),
                    DragInput::Mouse,
                    drag,
                    move |update, window, cx| {
                        let dx = update.offset.x.as_f32();
                        drag_state.update(cx, |state, cx| match update.phase {
                            DragPhase::Start => {
                                state.mouse_from = state.offset.value();
                                state.begin(open_at);
                                tap(state.follow(state.mouse_from + dx, open_at, 0.0), cx);
                            }
                            DragPhase::Move => {
                                tap(state.follow(state.mouse_from + dx, open_at, update.velocity.x), cx)
                            }
                            DragPhase::End => state.settle(open_at, update.velocity.x),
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
            .id(self.id)
            .relative()
            .w_full()
            .overflow_hidden()
            .on_scroll(on_pan)
            .child(actions)
            .child(
                div()
                    .relative()
                    .left(px(offset))
                    .w_full()
                    .bg(grouped_surface(theme))
                    .child(self.content)
                    .when(is_open, |this| {
                        // While open, a tap on the content closes the row instead of opening it.
                        this.child(
                            div()
                                .id("swipe-row-close")
                                .absolute()
                                .inset_0()
                                // Blocks taps on the content but lets the row's pans through.
                                .block_mouse_except_scroll()
                                .on_click(move |_, _, cx| close(cx)),
                        )
                    }),
            )
            .child(mouse_drag)
    }
}
