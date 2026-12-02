//! Shared pieces of the hyuskui iOS components: the iOS type scale and system colors, grouped-list
//! surfaces from the theme, a spring that can follow a finger, and drag / long-press handling that
//! works with touch on iOS and with the mouse on desktop and the web.

use std::{cell::OnceCell, rc::Rc, time::Duration};

use gpui::{
    hsla, App, Bounds, DispatchPhase, Edges, ElementId, Entity, Global, Hsla, LongPressEvent, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, SpringConfig, SpringState,
    TouchDragEvent, TouchPhase, Window,
};

use crate::theme::Theme;

/// iOS text sizes, in points (Apple's default "Large" Dynamic Type size).
pub mod text {
    pub const LARGE_TITLE: f32 = 34.0;
    pub const TITLE3: f32 = 20.0;
    pub const BODY: f32 = 17.0;
    pub const CALLOUT: f32 = 16.0;
    pub const SUBHEADLINE: f32 = 15.0;
    pub const FOOTNOTE: f32 = 13.0;
    pub const CAPTION: f32 = 12.0;
    pub const CAPTION2: f32 = 11.0;
    /// Tab bar labels.
    pub const TAB: f32 = 10.0;
}

/// Insets that replace the window's safe area, for a host that draws its own status bar and home
/// indicator around the app, such as the docs site's phone frame. Apps leave it unset.
pub struct SafeAreaOverride(pub Edges<Pixels>);

impl Global for SafeAreaOverride {}

/// The safe-area insets to lay out around: the notch or Dynamic Island and status bar at the top,
/// the home indicator at the bottom. Read these instead of `window.insets()` directly.
pub fn safe_area(window: &Window, cx: &App) -> Edges<Pixels> {
    cx.try_global::<SafeAreaOverride>()
        .map(|area| area.0)
        .unwrap_or_else(|| window.insets().safe_area)
}

/// Apple's minimum touch target.
pub const MIN_TAP: f32 = 44.0;

/// iOS system colors (light appearance), for icon tiles and accents.
pub mod system {
    use gpui::{rgb, Hsla};

    pub fn blue() -> Hsla {
        rgb(0x007aff).into()
    }
    pub fn green() -> Hsla {
        rgb(0x34c759).into()
    }
    pub fn indigo() -> Hsla {
        rgb(0x5856d6).into()
    }
    pub fn orange() -> Hsla {
        rgb(0xff9500).into()
    }
    pub fn pink() -> Hsla {
        rgb(0xff2d55).into()
    }
    pub fn purple() -> Hsla {
        rgb(0xaf52de).into()
    }
    pub fn red() -> Hsla {
        rgb(0xff3b30).into()
    }
    pub fn teal() -> Hsla {
        rgb(0x30b0c7).into()
    }
    pub fn yellow() -> Hsla {
        rgb(0xffcc00).into()
    }
    pub fn gray() -> Hsla {
        rgb(0x8e8e93).into()
    }
}

pub fn is_dark(theme: &Theme) -> bool {
    theme.background.l < 0.5
}

/// The page behind grouped lists, like `systemGroupedBackground`.
pub fn grouped_background(theme: &Theme) -> Hsla {
    if is_dark(theme) {
        theme.background
    } else {
        theme.muted
    }
}

/// A grouped list's cells and other raised surfaces, like `secondarySystemGroupedBackground`.
pub fn grouped_surface(theme: &Theme) -> Hsla {
    if is_dark(theme) {
        theme.card.blend(theme.foreground.opacity(0.04))
    } else {
        theme.background
    }
}

/// A row being pressed.
pub fn pressed(theme: &Theme) -> Hsla {
    theme.foreground.opacity(if is_dark(theme) { 0.12 } else { 0.08 })
}

/// Bars over content (tab bar, navigation bar): the background, slightly translucent.
pub fn bar_background(theme: &Theme) -> Hsla {
    theme.background.opacity(0.94)
}

/// The dimming behind sheets and action sheets.
pub fn scrim(progress: f32) -> Hsla {
    hsla(0.0, 0.0, 0.0, 0.4 * progress.clamp(0.0, 1.0))
}

/// Time on GPUI's clock since the first call. GPUI doesn't export its `Instant`.
pub fn clock(cx: &App) -> Duration {
    type SinceEpoch = Box<dyn Fn(&App) -> Duration>;
    thread_local! {
        static SINCE_EPOCH: OnceCell<SinceEpoch> = const { OnceCell::new() };
    }
    SINCE_EPOCH.with(|cell| {
        let since = cell.get_or_init(|| {
            let epoch = cx.background_executor().now();
            Box::new(move |cx: &App| cx.background_executor().now().saturating_duration_since(epoch))
        });
        since(cx)
    })
}

/// UIKit's default spring: critically damped, about half a second.
pub const SPRING: SpringConfig = SpringConfig::new(300.0, 34.6, 1.0);
/// A slightly bouncy spring, for things thrown by a finger.
pub const SPRING_BOUNCY: SpringConfig = SpringConfig::new(300.0, 28.0, 1.0);

/// A value on a spring. It can follow a finger (`follow`) and then be released toward a resting
/// place with the finger's velocity (`release`), the way UIKit hands gestures to animations.
pub struct Motion {
    config: SpringConfig,
    state: SpringState,
    target: f32,
    last: Option<Duration>,
    /// While a finger holds the value, it doesn't move on its own.
    held: bool,
}

impl Motion {
    pub fn new(value: f32) -> Self {
        Self {
            config: SPRING,
            state: SpringState { position: value, velocity: 0.0 },
            target: value,
            last: None,
            held: false,
        }
    }

    pub fn value(&self) -> f32 {
        self.state.position
    }

    pub fn target(&self) -> f32 {
        self.target
    }

    /// Animates to `target`, keeping the current velocity.
    pub fn animate_to(&mut self, target: f32) {
        self.held = false;
        self.target = target;
    }

    pub fn animate_with(&mut self, target: f32, config: SpringConfig) {
        self.config = config;
        self.animate_to(target);
    }

    /// Puts the value somewhere at once, at rest.
    pub fn jump(&mut self, value: f32) {
        self.held = false;
        self.state = SpringState { position: value, velocity: 0.0 };
        self.target = value;
    }

    /// Moves the value with a finger. Call `release` when the finger lifts.
    pub fn follow(&mut self, value: f32, velocity: f32) {
        self.held = true;
        self.state = SpringState { position: value, velocity };
        self.target = value;
    }

    /// Lets go toward `target`, carrying `velocity` (units per second) into the spring.
    pub fn release(&mut self, target: f32, velocity: f32) {
        self.held = false;
        self.state.velocity = velocity;
        self.target = target;
    }

    pub fn is_settled(&self) -> bool {
        self.held || self.config.is_settled(self.state, self.target, 0.5)
    }

    /// Steps the spring to now. Returns whether it is still moving.
    pub fn tick(&mut self, now: Duration) -> bool {
        let dt = self
            .last
            .map(|last| now.saturating_sub(last).as_secs_f32())
            .unwrap_or(0.0)
            .min(1.0 / 20.0);
        self.last = Some(now);
        if self.held {
            return false;
        }
        if self.is_settled() {
            self.state = SpringState { position: self.target, velocity: 0.0 };
            return false;
        }
        if dt > 0.0 {
            self.state = self.config.step(self.state, self.target, dt);
        }
        true
    }
}

/// A [`Motion`] kept across frames under `id`, stepped to now. Returns it and its value, and asks
/// for another frame while it moves.
pub fn use_motion(
    id: impl Into<ElementId>,
    initial: f32,
    window: &mut Window,
    cx: &mut App,
) -> (Entity<Motion>, f32) {
    let motion = window.use_keyed_state(id.into(), cx, |_, _| Motion::new(initial));
    let now = clock(cx);
    let (value, moving) = motion.update(cx, |motion, _| {
        let moving = motion.tick(now);
        (motion.value(), moving)
    });
    if moving {
        window.request_animation_frame();
    }
    (motion, value)
}

/// One step of a drag.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DragPhase {
    Start,
    Move,
    /// The finger or button lifted. `velocity` is in pixels per second.
    End,
}

#[derive(Clone, Copy, Debug)]
pub struct DragUpdate {
    pub phase: DragPhase,
    /// How far the pointer has moved since the drag began.
    pub offset: Point<Pixels>,
    /// Pixels per second at the last move.
    pub velocity: Point<f32>,
}

/// Which input a drag area listens to.
#[derive(Clone, Copy, PartialEq)]
pub enum DragInput {
    /// Fingers and the mouse. A touch that starts inside claims the whole gesture, so it can't
    /// also tap or scroll: use it for handles, not for content.
    TouchAndMouse,
    /// The mouse only, for content a finger moves some other way (such as a horizontal pan).
    Mouse,
}

const DRAG_SLOP: f32 = 6.0;

#[derive(Default)]
pub struct DragState {
    start: Option<Point<Pixels>>,
    active: bool,
    touch: bool,
    last: Option<(Point<Pixels>, Duration)>,
    velocity: Point<f32>,
}

impl DragState {
    fn sample(&mut self, position: Point<Pixels>, now: Duration) {
        if let Some((last, at)) = self.last {
            let dt = now.saturating_sub(at).as_secs_f32();
            if dt > 0.004 {
                self.velocity = Point {
                    x: (position.x - last.x).as_f32() / dt,
                    y: (position.y - last.y).as_f32() / dt,
                };
            }
        }
        self.last = Some((position, now));
    }

    fn update(&self, phase: DragPhase, position: Point<Pixels>) -> DragUpdate {
        let start = self.start.unwrap_or(position);
        DragUpdate { phase, offset: position - start, velocity: self.velocity }
    }
}

type DragHandler = Rc<dyn Fn(DragUpdate, &mut Window, &mut App)>;

/// Listens for drags that begin inside `bounds`. Call it from a `canvas` paint callback, where
/// the bounds are known. `state` keeps the drag across frames; make it with `use_keyed_state`.
/// `exclude` lists areas inside `bounds` (such as buttons) where a touch should stay a tap.
pub fn listen_for_drag(
    bounds: Bounds<Pixels>,
    exclude: Vec<Bounds<Pixels>>,
    input: DragInput,
    state: Entity<DragState>,
    handler: impl Fn(DragUpdate, &mut Window, &mut App) + 'static,
    window: &mut Window,
) {
    let handler: DragHandler = Rc::new(handler);
    let starts_here = move |position: Point<Pixels>| {
        bounds.contains(&position) && !exclude.iter().any(|area| area.contains(&position))
    };

    if input == DragInput::TouchAndMouse {
        let state = state.clone();
        let handler = handler.clone();
        let starts_here = starts_here.clone();
        window.on_mouse_event(move |event: &TouchDragEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble {
                return;
            }
            let now = clock(cx);
            match event.phase {
                TouchPhase::Started => {
                    if !starts_here(event.start_position) {
                        return;
                    }
                    window.prevent_default();
                    state.update(cx, |state, _| {
                        *state = DragState {
                            start: Some(event.start_position),
                            active: true,
                            touch: true,
                            ..Default::default()
                        };
                        state.sample(event.position, now);
                    });
                    let update = state.read(cx).update(DragPhase::Start, event.position);
                    handler(update, window, cx);
                }
                TouchPhase::Moved => {
                    if !state.read(cx).touch {
                        return;
                    }
                    let update = state.update(cx, |state, _| {
                        state.sample(event.position, now);
                        state.update(DragPhase::Move, event.position)
                    });
                    handler(update, window, cx);
                }
                TouchPhase::Ended | TouchPhase::Cancelled => {
                    if !state.read(cx).touch {
                        return;
                    }
                    let update = state.update(cx, |state, _| {
                        let update = state.update(DragPhase::End, event.position);
                        *state = DragState::default();
                        update
                    });
                    handler(update, window, cx);
                }
            }
        });
    }

    {
        let state = state.clone();
        window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
            if phase != DispatchPhase::Bubble || event.button != MouseButton::Left {
                return;
            }
            if starts_here(event.position) && !state.read(cx).touch {
                let now = clock(cx);
                state.update(cx, |state, _| {
                    *state = DragState { start: Some(event.position), ..Default::default() };
                    state.sample(event.position, now);
                });
            }
        });
    }
    {
        let state = state.clone();
        let handler = handler.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || event.pressed_button != Some(MouseButton::Left) {
                return;
            }
            let Some(start) = state.read(cx).start.filter(|_| !state.read(cx).touch) else {
                return;
            };
            let now = clock(cx);
            let moved = event.position - start;
            let was_active = state.read(cx).active;
            if !was_active && moved.x.abs().as_f32().max(moved.y.abs().as_f32()) < DRAG_SLOP {
                return;
            }
            let update = state.update(cx, |state, _| {
                state.active = true;
                state.sample(event.position, now);
                state.update(if was_active { DragPhase::Move } else { DragPhase::Start }, event.position)
            });
            handler(update, window, cx);
        });
    }
    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
        if event.button != MouseButton::Left || state.read(cx).touch || state.read(cx).start.is_none() {
            return;
        }
        let active = state.read(cx).active;
        if phase == DispatchPhase::Capture {
            // A drag isn't a click: keep the release from reaching the content's click handlers.
            if active {
                cx.stop_propagation();
                let update = state.update(cx, |state, _| {
                    let update = state.update(DragPhase::End, event.position);
                    *state = DragState::default();
                    update
                });
                handler(update, window, cx);
            } else {
                state.update(cx, |state, _| *state = DragState::default());
            }
        }
    });
}

/// Listens for a long press that begins inside `bounds`: a held finger on iOS, a right-click or
/// a held button with the mouse. Call it from a `canvas` paint callback.
pub fn listen_for_long_press(
    bounds: Bounds<Pixels>,
    handler: impl Fn(Point<Pixels>, &mut Window, &mut App) + 'static,
    window: &mut Window,
) {
    let handler = Rc::new(handler);
    {
        let handler = handler.clone();
        window.on_mouse_event(move |event: &LongPressEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble
                || event.phase != TouchPhase::Started
                || !bounds.contains(&event.start_position)
            {
                return;
            }
            window.prevent_default();
            handler(event.start_position, window, cx);
        });
    }
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
        if phase == DispatchPhase::Bubble
            && event.button == MouseButton::Right
            && bounds.contains(&event.position)
        {
            cx.stop_propagation();
            handler(event.position, window, cx);
        }
    });
}
