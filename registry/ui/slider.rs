use std::rc::Rc;

use gpui::{
    div, prelude::*, px, relative, App, Bounds, ElementId, EmptyView, FocusHandle,
    KeyDownEvent, MouseButton, Pixels, Point, Window,
};

use crate::theme::ActiveTheme;

type ChangeHandler = Rc<dyn Fn(&f32, &mut Window, &mut App) + 'static>;

const THUMB: Pixels = px(16.0);
const TRACK_HEIGHT: Pixels = px(6.0);
const RING: Pixels = px(4.0);
const THUMB_GROUP: &str = "slider-thumb";

/// A controlled slider: the parent view owns `value` and updates it in `on_change`.
/// Drag the thumb, click the track, or use the arrow, Home and End keys once focused.
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    disabled: bool,
    on_change: Option<ChangeHandler>,
}

/// Drag payload. `on_drag_move` fires for every listener of this type, so the id
/// keeps one slider's drag from moving the others on the page.
struct SliderDrag(ElementId);

/// Kept across frames because a mouse-down event carries no element bounds: the
/// last laid-out track bounds are what turn a click position into a value.
struct SliderState {
    track: Bounds<Pixels>,
    focus: FocusHandle,
}

#[derive(Clone, Copy)]
struct Scale {
    min: f32,
    max: f32,
    step: f32,
}

impl Scale {
    fn fraction(self, value: f32) -> f32 {
        if self.max <= self.min {
            return 0.0;
        }
        ((value - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
    }

    fn snap(self, value: f32) -> f32 {
        if self.max <= self.min {
            return self.min;
        }
        let value = value.clamp(self.min, self.max);
        if self.step <= 0.0 {
            return value;
        }
        let snapped = self.min + ((value - self.min) / self.step).round() * self.step;
        snapped.clamp(self.min, self.max)
    }

    /// The thumb travels `width - THUMB` so it never overhangs the track ends; the
    /// pointer maps over the same span so the thumb stays centered under the cursor.
    fn value_at(self, position: Point<Pixels>, track: Bounds<Pixels>) -> f32 {
        let span = f32::from(track.size.width - THUMB);
        if span <= 0.0 {
            return self.min;
        }
        let offset = f32::from(position.x - track.origin.x - THUMB / 2.0);
        self.snap(self.min + (offset / span).clamp(0.0, 1.0) * (self.max - self.min))
    }
}

impl Slider {
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        Self {
            id: id.into(),
            value,
            min: 0.0,
            max: 100.0,
            step: 1.0,
            disabled: false,
            on_change: None,
        }
    }

    pub fn min(mut self, min: f32) -> Self {
        self.min = min;
        self
    }

    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    /// Values snap to multiples of `step` from `min`. Zero or less disables snapping.
    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Receives the next value, already snapped and clamped. Only called when it changes.
    pub fn on_change(mut self, handler: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scale = Scale {
            min: self.min,
            max: self.max,
            step: self.step,
        };
        let value = self.value;
        let fraction = scale.fraction(value);
        let disabled = self.disabled;

        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| SliderState {
            track: Bounds::default(),
            focus: cx.focus_handle(),
        });
        let focus = state.read(cx).focus.clone();
        let keyboard_focused = focus.is_focused(window) && window.last_input_was_keyboard();

        let theme = cx.theme();
        let ring = theme.ring.opacity(0.5);

        // Only report real changes, so a drag that stays on one step doesn't re-render the parent.
        let emit = self.on_change.filter(|_| !disabled).map(|handler| {
            Rc::new(move |next: f32, window: &mut Window, cx: &mut App| {
                if next != value {
                    handler(&next, window, cx);
                }
            })
        });

        // The ring is its own circle behind the thumb: a spread box shadow keeps the
        // thumb's corner radius and comes out as a rounded square.
        let thumb = div()
            .id("thumb")
            .group(THUMB_GROUP)
            .absolute()
            .top_0()
            .left(relative(fraction))
            .size(THUMB)
            .child(
                div()
                    .absolute()
                    .top(-RING)
                    .left(-RING)
                    .size(THUMB + RING * 2.0)
                    .rounded_full()
                    .when(keyboard_focused, |this| this.bg(ring))
                    .when(!disabled, |this| this.group_hover(THUMB_GROUP, |style| style.bg(ring))),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size(THUMB)
                    .rounded_full()
                    .border_1()
                    .border_color(theme.primary)
                    .bg(theme.background)
                    .shadow_sm(),
            );

        div()
            .on_children_prepainted({
                let state = state.clone();
                move |bounds, _, cx| {
                    if let Some(track) = bounds.first().copied() {
                        state.update(cx, |state, _| state.track = track);
                    }
                }
            })
            .id(self.id.clone())
            .when(!disabled, |this| this.track_focus(&focus))
            .relative()
            .flex()
            .items_center()
            .w_full()
            .h(THUMB)
            .when(disabled, |this| this.opacity(0.5).cursor_not_allowed())
            .when(!disabled, |this| this.cursor_pointer())
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(TRACK_HEIGHT)
                    .rounded_full()
                    .bg(theme.muted)
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .top_0()
                            .bottom_0()
                            .w(relative(fraction))
                            .rounded_full()
                            .bg(theme.primary),
                    ),
            )
            // Inset by one thumb width so `left(relative(fraction))` lands the thumb's left
            // edge on `fraction * (width - THUMB)`, keeping it inside the track at both ends.
            .child(div().absolute().top_0().bottom_0().left_0().right(THUMB).child(thumb))
            .when_some(emit, |this, emit| {
                let id = self.id.clone();
                this.on_mouse_down(MouseButton::Left, {
                    let emit = emit.clone();
                    let state = state.clone();
                    move |event, window, cx| {
                        let track = state.read(cx).track;
                        emit(scale.value_at(event.position, track), window, cx);
                    }
                })
                .on_drag(SliderDrag(id.clone()), |_, _, _, cx| cx.new(|_| EmptyView))
                .on_drag_move::<SliderDrag>({
                    let emit = emit.clone();
                    move |event, window, cx| {
                        if event.drag(cx).0 == id {
                            emit(scale.value_at(event.event.position, event.bounds), window, cx);
                        }
                    }
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let step = if scale.step > 0.0 {
                        scale.step
                    } else {
                        (scale.max - scale.min) / 100.0
                    };
                    let next = match event.keystroke.key.as_str() {
                        "left" | "down" => value - step,
                        "right" | "up" => value + step,
                        "pagedown" => value - step * 10.0,
                        "pageup" => value + step * 10.0,
                        "home" => scale.min,
                        "end" => scale.max,
                        _ => return,
                    };
                    cx.stop_propagation();
                    emit(scale.snap(next), window, cx);
                })
            })
    }
}
