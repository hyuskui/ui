use std::rc::Rc;

use gpui::{
    canvas, div, prelude::*, px, relative, AnimationExt, App, Bounds, ElementId, EmptyView, FocusHandle, Hsla,
    KeyDownEvent, MouseButton, Pixels, Point, SpringAnimation, SpringConfig, SpringPlayback, Window, HitboxBehavior
};

use crate::theme::{focus_visible, ActiveTheme, FocusRing};
use crate::touch::{listen_for_drag, DragInput, DragPhase, DragState};

type ChangeHandler = Rc<dyn Fn(&f32, &mut Window, &mut App) + 'static>;
type ValuesChangeHandler = Rc<dyn Fn(&Vec<f32>, &mut Window, &mut App) + 'static>;

/// shadcn's nova slider: a 12px thumb on a 4px track, with a 3px ring on hover, focus or drag.
const THUMB: Pixels = px(12.0);
const TRACK_HEIGHT: Pixels = px(4.0);
const RING: Pixels = px(3.0);
/// Critically damped and quick (~150ms), like shadcn's `transition-[color,box-shadow]`; also
/// carries the thumb and fill to a clicked or keyed value.
const EASE: SpringConfig = SpringConfig::new(900.0, 60.0, 1.0);

/// The direction the track runs in.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum SliderOrientation {
    /// Left to right, filling the parent's width.
    #[default]
    Horizontal,
    /// Bottom to top, filling the parent's height. Give the parent a height.
    Vertical,
}

/// A controlled slider: the parent view owns `value` and updates it in `on_change`.
/// Drag the thumb, click the track, or use the arrow, Home and End keys once focused.
/// Pass several values with `values` for a range or more thumbs.
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    values: Vec<f32>,
    min: f32,
    max: f32,
    step: f32,
    disabled: bool,
    orientation: SliderOrientation,
    focus_handle: Option<FocusHandle>,
    on_change: Option<ChangeHandler>,
    on_values_change: Option<ValuesChangeHandler>,
}

/// Drag payload. `on_drag_move` fires for every listener of this type, so the id
/// keeps one slider's drag from moving the others on the page.
struct SliderDrag(ElementId);

/// Kept across frames because a mouse-down event carries no element bounds: the
/// last laid-out track bounds are what turn a click position into a value.
struct SliderState {
    track: Bounds<Pixels>,
    focus: FocusHandle,
    /// The thumb that the last click or drag grabbed, and that the keyboard moves.
    active: usize,
    /// The thumb under the pointer, which shows its ring.
    hovered: Option<usize>,
}

#[derive(Clone, Copy)]
struct Scale {
    min: f32,
    max: f32,
    step: f32,
    vertical: bool,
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

    /// The thumb travels `length - THUMB` so it never overhangs the track ends; the
    /// pointer maps over the same span so the thumb stays centered under the cursor.
    /// Vertical sliders put `min` at the bottom.
    fn value_at(self, position: Point<Pixels>, track: Bounds<Pixels>) -> f32 {
        let (length, offset) = if self.vertical {
            (track.size.height, track.bottom() - position.y - THUMB / 2.0)
        } else {
            (track.size.width, position.x - track.origin.x - THUMB / 2.0)
        };
        let span = f32::from(length - THUMB);
        if span <= 0.0 {
            return self.min;
        }
        let offset = f32::from(offset);
        self.snap(self.min + (offset / span).clamp(0.0, 1.0) * (self.max - self.min))
    }
}

/// The thumb a click at `value` should grab: the nearest one. Among thumbs stacked on the
/// same value, a click above them takes the last and a click below takes the first, so
/// they can always be pulled apart.
fn nearest_thumb(values: &[f32], value: f32) -> usize {
    let mut best = 0;
    for (ix, &thumb) in values.iter().enumerate() {
        let distance = (thumb - value).abs();
        let best_distance = (values[best] - value).abs();
        if distance < best_distance || (distance == best_distance && value > thumb) {
            best = ix;
        }
    }
    best
}

impl Slider {
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        Self {
            id: id.into(),
            values: vec![value],
            min: 0.0,
            max: 100.0,
            step: 1.0,
            disabled: false,
            orientation: SliderOrientation::default(),
            focus_handle: None,
            on_change: None,
            on_values_change: None,
        }
    }

    /// Replaces the single value with one thumb per value, in ascending order. Two values
    /// make a range slider and the track fills between them. A thumb can't be dragged past
    /// its neighbours. Read changes with `on_values_change`.
    pub fn values(mut self, values: impl IntoIterator<Item = f32>) -> Self {
        let values: Vec<f32> = values.into_iter().collect();
        if !values.is_empty() {
            self.values = values;
        }
        self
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

    /// Runs the track horizontally (the default) or vertically, with `min` at the bottom.
    pub fn orientation(mut self, orientation: SliderOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Receives the next value, already snapped and clamped. Only called when it changes.
    /// With several thumbs it receives the value of the thumb that moved.
    /// Focus the slider through this handle, such as `form.focus_handle(..)` or one from
    /// `cx.focus_handle()`, to move focus to it from code. Without one it keeps its own.
    pub fn focus_handle(mut self, handle: FocusHandle) -> Self {
        self.focus_handle = Some(handle);
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Receives every thumb's value, in order, whenever one of them changes.
    pub fn on_values_change(
        mut self,
        handler: impl Fn(&Vec<f32>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_values_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let vertical = self.orientation == SliderOrientation::Vertical;
        let scale = Scale {
            min: self.min,
            max: self.max,
            step: self.step,
            vertical,
        };
        let values = Rc::new(self.values);
        let disabled = self.disabled;

        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| SliderState {
            track: Bounds::default(),
            focus: cx.focus_handle(),
            active: 0,
            hovered: None,
        });
        let (focus, active, hovered) = {
            let state = state.read(cx);
            (state.focus.clone(), state.active.min(values.len() - 1), state.hovered)
        };
        let focus = self.focus_handle.unwrap_or(focus).tab_stop(!disabled);
        // Like CSS `:focus-visible`: for keyboard use and after the form moves focus here.
        let keyboard_focused = focus_visible(&focus, window, cx);

        let theme = cx.theme();
        // A disabled slider is drawn at half strength. shadcn fades the whole control as one
        // layer, so the thumb still hides the fill under it; GPUI fades each element on its
        // own, so the colors are blended onto the background instead.
        let faded = |color: Hsla| if disabled { theme.background.blend(color.opacity(0.5)) } else { color };
        let ring = theme.ring.opacity(0.5);
        let primary = faded(theme.primary);
        let (track_bg, thumb_border) = (faded(theme.muted), faded(theme.ring));
        // Clicks and keys glide the thumb and fill to the new value; a drag follows the pointer
        // exactly.
        let playback = if cx.has_active_drag() {
            SpringPlayback::Completed
        } else {
            SpringPlayback::Running
        };
        let glide = move |to: f32| SpringAnimation::new(EASE).to(to).playback(playback);

        // A lone thumb fills from `min`; several fill between the outermost thumbs.
        let (fill_from, fill_to) = if values.len() == 1 {
            (0.0, scale.fraction(values[0]))
        } else {
            let lowest = values.iter().copied().fold(f32::INFINITY, f32::min);
            let highest = values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            (scale.fraction(lowest), scale.fraction(highest))
        };

        // Moves one thumb, kept between its neighbours. Only real changes are reported, so a
        // drag that stays on one step doesn't re-render the parent.
        let has_handler = self.on_change.is_some() || self.on_values_change.is_some();
        let emit = (has_handler && !disabled).then(|| {
            let on_change = self.on_change;
            let on_values_change = self.on_values_change;
            let values = values.clone();
            Rc::new(move |thumb: usize, next: f32, window: &mut Window, cx: &mut App| {
                let low = thumb.checked_sub(1).map_or(scale.min, |ix| values[ix]);
                let high = values.get(thumb + 1).copied().unwrap_or(scale.max);
                let next = next.clamp(low, high);
                if next == values[thumb] {
                    return;
                }
                if let Some(handler) = &on_change {
                    handler(&next, window, cx);
                }
                if let Some(handler) = &on_values_change {
                    let mut all = (*values).clone();
                    all[thumb] = next;
                    handler(&all, window, cx);
                }
            })
        });

        // The ring is its own circle behind the thumb: a spread box shadow keeps the
        // thumb's corner radius and comes out as a rounded square. It grows in on hover or
        // keyboard focus.
        let thumbs = values.iter().enumerate().map(|(ix, &value)| {
            let fraction = scale.fraction(value);
            let dragging = cx.has_active_drag() && ix == active;
            let ringed = !disabled && (hovered == Some(ix) || dragging || (keyboard_focused && ix == active));
            let state = state.clone();
            div()
                .id(("thumb", ix))
                .absolute()
                .size(THUMB)
                .on_hover(move |hovered, _, cx| {
                    state.update(cx, |state, cx| {
                        let next = match *hovered {
                            true => Some(ix),
                            false if state.hovered == Some(ix) => None,
                            false => state.hovered,
                        };
                        if state.hovered != next {
                            state.hovered = next;
                            cx.notify();
                        }
                    })
                })
                .child(div().with_spring(
                    "ring",
                    SpringAnimation::new(EASE).to(ringed),
                    move |this, phase| {
                        let spread = RING * phase.interpolate_clamped(0.0, 1.0);
                        this.absolute()
                            .top(-spread)
                            .left(-spread)
                            .size(THUMB + spread * 2.0)
                            .rounded_full()
                            .bg(ring)
                    },
                ))
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size(THUMB)
                        .rounded_full()
                        .border_1()
                        .border_color(thumb_border)
                        // `bg-white` in both themes.
                        .bg(gpui::white()),
                )
                .with_spring(("thumb-at", ix), glide(fraction), move |this, fraction| {
                    if vertical {
                        this.left_0().top(relative(1.0 - fraction))
                    } else {
                        this.top_0().left(relative(fraction))
                    }
                })
        });

        // Each end of the fill glides with its thumb. The fill runs between thumb centers, so it
        // sits in a lane inset by half a thumb at each end; a lone thumb's fill also covers the
        // half thumb before the lane, from the very start of the track.
        let half = THUMB / 2.0;
        let lone = values.len() == 1;
        let fill = div()
            .absolute()
            .when(vertical, |this| this.left_0().right_0().top(half).bottom(half))
            .when(!vertical, |this| this.top_0().bottom_0().left(half).right(half))
            .with_spring("fill-from", glide(fill_from), move |this, from| {
                this.child(div().absolute().bg(primary).with_spring(
                    "fill-to",
                    glide(fill_to),
                    move |this, to| {
                        let length = relative((to - from).max(0.0));
                        if vertical {
                            this.left_0().right_0().bottom(relative(from)).h(length)
                        } else {
                            this.top_0().bottom_0().left(relative(from)).w(length)
                        }
                    },
                ))
            });
        let lead = lone.then(|| {
            div()
                .absolute()
                .bg(primary)
                .when(vertical, |this| this.left_0().right_0().bottom_0().h(half))
                .when(!vertical, |this| this.top_0().bottom_0().left_0().w(half))
        });

        let track = div()
            .relative()
            .rounded_full()
            .overflow_hidden()
            .bg(track_bg)
            .when(vertical, |this| this.h_full().w(TRACK_HEIGHT))
            .when(!vertical, |this| this.w_full().h(TRACK_HEIGHT))
            .children(lead)
            .child(fill);

        // Inset by one thumb so `relative(fraction)` lands the thumb's leading edge on
        // `fraction * (length - THUMB)`, keeping it inside the track at both ends.
        let thumb_lane = div()
            .absolute()
            .top_0()
            .left_0()
            .when(vertical, |this| this.right_0().bottom(THUMB))
            .when(!vertical, |this| this.bottom_0().right(THUMB))
            .children(thumbs);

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
            .when(!disabled, |this| this.track_focus(&focus).end_visible_focus_on_press(&focus, cx))
            .relative()
            .flex()
            .items_center()
            .justify_center()
            // As tall as the thumb for pointer hits, but laid out as the 4px track, like
            // shadcn's slider: the thumb overhangs it.
            .when(vertical, |this| this.h_full().w(THUMB).mx(-(THUMB - TRACK_HEIGHT) / 2.0).flex_col())
            .when(!vertical, |this| this.w_full().h(THUMB).my(-(THUMB - TRACK_HEIGHT) / 2.0))
            .when(disabled, |this| this.cursor_not_allowed())
            .when(!disabled, |this| this.cursor_pointer())
            .child(track)
            .child(thumb_lane)
            .when_some(emit.clone(), |this, emit| {
                // A finger drag (on iOS, or in a phone's browser) turns into scrolling unless the
                // slider claims it; mouse drags are handled below.
                let state = state.clone();
                let values = values.clone();
                let drag = window.use_keyed_state((self.id.clone(), "touch-drag"), cx, |_, _| DragState::default());
                this.child(
                    canvas(
                        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                        move |_, hitbox, window, _| {
                            listen_for_drag(
                                hitbox,
                                Vec::new(),
                                DragInput::Touch,
                                drag,
                                move |update, window, cx| {
                                    let track = state.read(cx).track;
                                    let next = scale.value_at(update.position, track);
                                    if update.phase == DragPhase::Start {
                                        let thumb = nearest_thumb(&values, next);
                                        state.update(cx, |state, _| state.active = thumb);
                                    }
                                    let thumb = state.read(cx).active;
                                    emit(thumb, next, window, cx);
                                },
                                window,
                            );
                        },
                    )
                    .absolute()
                    .inset_0(),
                )
            })
            .when_some(emit, |this, emit| {
                let id = self.id.clone();
                this.on_mouse_down(MouseButton::Left, {
                    let emit = emit.clone();
                    let state = state.clone();
                    let values = values.clone();
                    move |event, window, cx| {
                        let track = state.read(cx).track;
                        let next = scale.value_at(event.position, track);
                        let thumb = nearest_thumb(&values, next);
                        state.update(cx, |state, _| state.active = thumb);
                        emit(thumb, next, window, cx);
                    }
                })
                .on_drag(SliderDrag(id.clone()), |_, _, _, cx| cx.new(|_| EmptyView))
                .on_drag_move::<SliderDrag>({
                    let emit = emit.clone();
                    let state = state.clone();
                    move |event, window, cx| {
                        if event.drag(cx).0 == id {
                            let thumb = state.read(cx).active;
                            emit(thumb, scale.value_at(event.event.position, event.bounds), window, cx);
                        }
                    }
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let value = values[active];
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
                        "tab" if values.len() > 1 => {
                            // Tab walks the thumbs before leaving the slider.
                            let next = if event.keystroke.modifiers.shift {
                                active.checked_sub(1)
                            } else {
                                Some(active + 1).filter(|&ix| ix < values.len())
                            };
                            let Some(next) = next else { return };
                            cx.stop_propagation();
                            state.update(cx, |state, _| state.active = next);
                            window.refresh();
                            return;
                        }
                        _ => return,
                    };
                    cx.stop_propagation();
                    emit(active, scale.snap(next), window, cx);
                })
            })
    }
}
