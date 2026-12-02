use std::{
    cell::OnceCell,
    collections::{HashMap, HashSet},
    future::Future,
    rc::Rc,
    time::Duration,
};

use gpui::{
    anchored, canvas, deferred, div, point, prelude::*, px, svg, Anchor, AnimationExt, AnyElement, App,
    ClickEvent, FontWeight, Global, Hsla, Pixels, SharedString, SpringAnimation, SpringConfig,
    TimedTransformation, Transformation, Window,
};

use crate::icons::{CIRCLE_CHECK, INFO, LOADER_CIRCLE, OCTAGON_X, TRIANGLE_ALERT, X};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};

const MONO: &str = "Geist Mono";

/// Base UI's default lifetime. It pauses while the pointer is over the stack.
const DURATION: Duration = Duration::from_secs(5);
/// Older toasts fade out once this many are on screen (Base UI's `limit`).
const MAX_VISIBLE: usize = 3;
/// One turn of the loading icon.
const TURN: Duration = Duration::from_millis(1000);
/// shadcn's toast slides in and out over 500ms.
const ENTER: Duration = Duration::from_millis(500);
const EXIT: Duration = Duration::from_millis(500);
/// The space between toasts when the stack is expanded (`--gap`).
const GAP: Pixels = px(12.0);
/// How far each older toast peeks above the one in front while collapsed (`--peek`).
const PEEK: Pixels = px(12.0);
/// Toast width: the viewport's `max-w-sm`.
const WIDTH: Pixels = px(384.0);
/// Each older toast in a collapsed stack is scaled down by this much more.
const STEP_SCALE: f32 = 0.1;
/// Height assumed for a toast before it has been laid out once.
const FALLBACK_HEIGHT: Pixels = px(62.0);
/// Critically damped, settling in about 500ms like the stack's
/// `transform 500ms cubic-bezier(0.22, 1, 0.36, 1)`.
const STACK_SPRING: SpringConfig = SpringConfig::new(120.0, 22.0, 1.0);

/// `cubic-bezier(0.22, 1, 0.36, 1)`, the toast's enter and exit timing.
fn ease(t: f32) -> f32 {
    let (x1, y1, x2, y2) = (0.22, 1.0, 0.36, 1.0);
    let sample = |a: f32, b: f32, s: f32| {
        let r = 1.0 - s;
        3.0 * r * r * s * a + 3.0 * r * s * s * b + s * s * s
    };
    let t = t.clamp(0.0, 1.0);
    let (mut lo, mut hi, mut s) = (0.0_f32, 1.0_f32, t);
    for _ in 0..24 {
        let x = sample(x1, x2, s);
        if (x - t).abs() < 1e-4 {
            break;
        }
        if x < t {
            lo = s;
        } else {
            hi = s;
        }
        s = (lo + hi) / 2.0;
    }
    sample(y1, y2, s)
}

/// Time on GPUI's clock since the first call. GPUI doesn't export its `Instant`, so moments are
/// kept as offsets from one reading.
fn clock(cx: &App) -> Duration {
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

/// A toast's eased 0..1 presence. An interrupted run continues from where it is.
#[derive(Clone, Copy, Default)]
struct Presence {
    shown: bool,
    from: f32,
    since: Duration,
}

impl Presence {
    fn value(&self, now: Duration) -> f32 {
        let target = if self.shown { 1.0 } else { 0.0 };
        let span = (target - self.from).abs();
        let duration = if self.shown { ENTER } else { EXIT }.as_secs_f32() * span;
        if span == 0.0 || duration <= 0.0 {
            return target;
        }
        let t = (now.saturating_sub(self.since).as_secs_f32() / duration).min(1.0);
        self.from + (target - self.from) * ease(t)
    }

    /// Returns the value now and whether it is still moving.
    fn update(&mut self, shown: bool, cx: &App) -> (f32, bool) {
        let now = clock(cx);
        if shown != self.shown {
            self.from = self.value(now);
            self.shown = shown;
            self.since = now;
        }
        if cx.reduce_motion() {
            self.from = if shown { 1.0 } else { 0.0 };
        }
        let value = self.value(now);
        (value, value != if shown { 1.0 } else { 0.0 })
    }
}

/// How far a toast is in or out, its height when last laid out, which its slot in the stack
/// grows and shrinks by so the toasts around it glide instead of jumping, and when it expires.
#[derive(Default)]
struct ToastMotion {
    presence: Presence,
    height: Option<Pixels>,
    deadline: Option<Duration>,
}

type ActionHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// The status a toast reports. Every kind but `Default` shows an icon before the title.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum ToastKind {
    /// Text only.
    #[default]
    Default,
    /// A check mark, for work that finished.
    Success,
    /// An "i" in a circle, for neutral news.
    Info,
    /// A warning triangle, for something to look at.
    Warning,
    /// A crossed octagon in the destructive color, for something that failed.
    Error,
    /// A spinning loader, for work still running. See [`toast_promise`].
    Loading,
}

impl ToastKind {
    fn icon(self, color: Hsla, destructive: Hsla) -> Option<AnyElement> {
        let data = match self {
            ToastKind::Default => return None,
            ToastKind::Success => CIRCLE_CHECK,
            ToastKind::Info => INFO,
            ToastKind::Warning => TRIANGLE_ALERT,
            ToastKind::Error => OCTAGON_X,
            ToastKind::Loading => LOADER_CIRCLE,
        };
        let color = if self == ToastKind::Error { destructive } else { color };
        let icon = svg().data(data).flex_none().size(px(16.0)).text_color(color);
        Some(if self == ToastKind::Loading {
            // Spins the painted sprite each frame, so the toast itself isn't re-rendered.
            icon.with_timed_transformation(TimedTransformation::rotation(TURN, Transformation::default()))
                .into_any_element()
        } else {
            icon.into_any_element()
        })
    }
}

/// A message for [`toast`]. `Toast::default().description(...)` makes one with no title, like
/// shadcn's `toast.add({ description })`.
#[derive(Clone, Default)]
pub struct Toast {
    title: SharedString,
    description: Option<SharedString>,
    code: Option<SharedString>,
    action: Option<(SharedString, ActionHandler)>,
    kind: ToastKind,
}

impl Toast {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            code: None,
            action: None,
            kind: ToastKind::default(),
        }
    }

    /// Sets the status icon shown before the title.
    pub fn kind(mut self, kind: ToastKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// A block of monospaced text under the description, with its line breaks and
    /// indentation kept, like shadcn's form demos showing the submitted values as JSON.
    pub fn code(mut self, code: impl Into<SharedString>) -> Self {
        self.code = Some(code.into());
        self
    }

    /// A button on the toast, such as "Undo". Clicking it also dismisses the toast.
    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((label.into(), Rc::new(handler)));
        self
    }
}

/// Every live toast, shared by whoever calls [`toast`] and the one [`Toaster`] that draws them.
#[derive(Default)]
struct ToastQueue {
    toasts: Vec<(usize, Toast)>,
    next_id: usize,
    /// Dismissed toasts still animating out; they leave `toasts` once they have.
    dismissed: HashSet<usize>,
    motion: HashMap<usize, ToastMotion>,
    /// The pointer is over the stack, so it fans out into a list (Base UI's expanded state)
    /// and every timer waits.
    expanded: bool,
    /// When the pointer arrived, so the timers can be pushed back by the time it stayed.
    paused_at: Option<Duration>,
}

impl Global for ToastQueue {}

impl ToastQueue {
    /// Advances every toast's motion and drops the dismissed ones that finished leaving.
    /// Returns what to draw this frame and whether anything moves.
    fn frame(&mut self, cx: &App) -> (Vec<Row>, bool) {
        let live: Vec<usize> = self
            .toasts
            .iter()
            .map(|(id, _)| *id)
            .filter(|id| !self.dismissed.contains(id))
            .collect();
        // Older toasts past the limit fold away, and come back when newer ones go.
        let shown = &live[live.len().saturating_sub(MAX_VISIBLE)..];
        let mut rows = Vec::new();
        let mut animating = false;
        let mut finished = Vec::new();
        for (id, toast) in &self.toasts {
            let motion = self.motion.entry(*id).or_default();
            let is_shown = shown.contains(id);
            let (value, moving) = motion.presence.update(is_shown, cx);
            animating |= moving;
            if is_shown || moving {
                rows.push(Row {
                    id: *id,
                    toast: toast.clone(),
                    presence: value,
                    height: motion.height,
                    leaving: self.dismissed.contains(id),
                });
            } else if self.dismissed.contains(id) {
                finished.push(*id);
            }
        }
        for id in finished {
            self.toasts.retain(|(toast_id, _)| *toast_id != id);
            self.dismissed.remove(&id);
            self.motion.remove(&id);
        }
        (rows, animating)
    }

    fn set_expanded(&mut self, expanded: bool, now: Duration) {
        if expanded == self.expanded {
            return;
        }
        self.expanded = expanded;
        if expanded {
            self.paused_at = Some(now);
        } else if let Some(since) = self.paused_at.take() {
            let paused = now.saturating_sub(since);
            for motion in self.motion.values_mut() {
                if let Some(deadline) = &mut motion.deadline {
                    *deadline += paused;
                }
            }
        }
    }
}

/// A toast as drawn this frame.
struct Row {
    id: usize,
    toast: Toast,
    /// 0..1, eased.
    presence: f32,
    height: Option<Pixels>,
    /// Dismissed and sliding out, rather than folding away behind newer toasts.
    leaving: bool,
}

/// Shows `toast` in the app's [`Toaster`] and dismisses it after five seconds, not counting
/// time the pointer spends over the stack.
pub fn toast(toast: Toast, cx: &mut App) {
    let id = push(toast, cx);
    dismiss_later(id, cx);
}

/// Shows `loading` until `task` finishes, then swaps in the toast it resolves to and dismisses
/// that after five seconds. `loading` shows a spinner unless it already has a kind; resolve to
/// a `Success` or `Error` toast to report how it went.
pub fn toast_promise(loading: Toast, task: impl Future<Output = Toast> + 'static, cx: &mut App) {
    let loading = if loading.kind == ToastKind::Default {
        loading.kind(ToastKind::Loading)
    } else {
        loading
    };
    let id = push(loading, cx);
    cx.spawn(async move |cx| {
        let result = task.await;
        cx.update(|cx| {
            replace(id, result, cx);
            dismiss_later(id, cx);
        });
    })
    .detach();
}

fn push(toast: Toast, cx: &mut App) -> usize {
    let queue = cx.default_global::<ToastQueue>();
    let id = queue.next_id;
    queue.next_id += 1;
    queue.toasts.push((id, toast));
    // A Global has no observers, so redraw explicitly.
    cx.refresh_windows();
    id
}

/// Updates a toast in place. Does nothing if it was already dismissed.
fn replace(id: usize, toast: Toast, cx: &mut App) {
    if let Some(queue) = cx.try_global::<ToastQueue>()
        && queue.toasts.iter().any(|(toast_id, _)| *toast_id == id)
        && !queue.dismissed.contains(&id)
    {
        let queue = cx.global_mut::<ToastQueue>();
        if let Some(entry) = queue.toasts.iter_mut().find(|(toast_id, _)| *toast_id == id) {
            entry.1 = toast;
        }
        cx.refresh_windows();
    }
}

fn dismiss_later(id: usize, cx: &mut App) {
    let deadline = clock(cx) + DURATION;
    if !cx.has_global::<ToastQueue>() {
        return;
    }
    cx.global_mut::<ToastQueue>().motion.entry(id).or_default().deadline = Some(deadline);
    cx.spawn(async move |cx| {
        loop {
            // How long until the deadline, or None once it has passed; a hovered stack waits.
            let wait = cx.update(|cx| {
                let queue = cx.try_global::<ToastQueue>()?;
                let deadline = queue.motion.get(&id)?.deadline?;
                if queue.expanded {
                    return Some(Some(Duration::from_millis(100)));
                }
                Some(deadline.checked_sub(clock(cx)).filter(|wait| !wait.is_zero()))
            });
            match wait {
                Some(Some(wait)) => cx.background_executor().timer(wait).await,
                Some(None) => {
                    cx.update(|cx| dismiss(id, cx));
                    break;
                }
                None => break,
            }
        }
    })
    .detach();
}

/// Removes a toast before its timer runs out. It slides and fades out, and the toasts around
/// it close the gap.
pub fn dismiss(id: usize, cx: &mut App) {
    if let Some(queue) = cx.try_global::<ToastQueue>()
        && queue.toasts.iter().any(|(toast_id, _)| *toast_id == id)
        && !queue.dismissed.contains(&id)
    {
        cx.global_mut::<ToastQueue>().dismissed.insert(id);
        cx.refresh_windows();
    }
}

/// Draws the toasts in the bottom-right corner of the window, shadcn's base-nova toast (Base
/// UI's Toast). Render it once, anywhere.
#[derive(IntoElement, Default)]
pub struct Toaster;

impl Toaster {
    pub fn new() -> Self {
        Self
    }
}

impl RenderOnce for Toaster {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (toasts, animating) = if cx.has_global::<ToastQueue>() {
            cx.update_global::<ToastQueue, _>(|queue, cx| queue.frame(cx))
        } else {
            (Vec::new(), false)
        };
        if animating {
            window.request_animation_frame();
        }
        // Toasts don't call mark_overlay: they aren't modal. They report a ToastArea instead, so a
        // docs preview can float them in the page's corner without blocking the page.
        let theme = cx.theme();
        let viewport = window.viewport_size();
        let margin = px(16.0);
        let expanded = cx.try_global::<ToastQueue>().is_some_and(|queue| queue.expanded);
        let radius = theme.radius_2xl();

        // Newest first: depth 0 is the toast in front.
        let rows: Vec<_> = toasts.into_iter().rev().enumerate().collect();
        let height_of = |height: Option<Pixels>| height.unwrap_or(FALLBACK_HEIGHT);
        let front_height = rows.first().map_or(FALLBACK_HEIGHT, |(_, row)| height_of(row.height));
        // Expanded, each toast sits GAP above every newer one; collapsed, each older one takes
        // the front toast's height, shrinks by STEP_SCALE toward its bottom edge and peeks PEEK
        // above the one in front.
        let mut expanded_offsets = Vec::with_capacity(rows.len());
        let mut offset = px(0.0);
        for (_, row) in &rows {
            expanded_offsets.push(offset);
            offset += (height_of(row.height) + GAP) * row.presence.clamp(0.0, 1.0);
        }
        let stack_height = if expanded {
            (offset - GAP).max(front_height)
        } else {
            front_height + PEEK * rows.len().saturating_sub(1).min(MAX_VISIBLE - 1) as f32
        };

        // Painted oldest first, so the newest toast ends up on top of the deck.
        let mut rows = rows;
        rows.reverse();

        let showing = !rows.is_empty();
        // Tells a host where the toasts are; see `ToastArea`.
        let area = canvas(
            |bounds, _, cx| cx.default_global::<crate::theme::ToastArea>().0 = Some(bounds),
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        let stack = div()
            .id("toaster")
            .when(showing, |this| this.child(area))
            // Blocks the page behind the toasts; the cards themselves don't, so hovering any of
            // them still reaches this stack's hover handler. With no toasts it lets clicks through.
            .when(showing, |this| this.occlude())
            .relative()
            .w(WIDTH)
            .h(stack_height)
            .on_hover(|hovered, window, cx| {
                if cx.has_global::<ToastQueue>() {
                    let now = clock(cx);
                    cx.global_mut::<ToastQueue>().set_expanded(*hovered, now);
                    window.refresh();
                }
            })
            .children(rows.into_iter().map(|(depth, row)| {
                let Row { id, toast, presence, height, leaving } = row;
                let shown = presence.clamp(0.0, 1.0);
                let action = toast.action.map(|(label, handler)| {
                    Button::new(("toast-action", id), label)
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_click(move |event, window, cx| {
                            handler(event, window, cx);
                            dismiss(id, cx);
                        })
                });
                let close = Button::new(("toast-close", id), "")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .icon_only()
                    .leading(svg().data(X).size(px(16.0)).text_color(theme.muted_foreground))
                    .on_click(move |_, _, cx| dismiss(id, cx));
                let own_height = height_of(height);
                let title = (!toast.title.is_empty()).then_some(toast.title);
                let content = div()
                    .flex_1()
                    // Without a zero minimum width, a long description widens the toast
                    // instead of wrapping.
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap_3()
                    .children(toast.kind.icon(theme.foreground, theme.destructive))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .when_some(title, |this, title| {
                                this.child(div().font_weight(FontWeight::MEDIUM).child(title))
                            })
                            .when_some(toast.description, |this, description| {
                                this.child(div().text_color(theme.muted_foreground).child(description))
                            })
                            .when_some(toast.code, |this, code| {
                                this.child(
                                    div()
                                        .mt_1()
                                        .w_full()
                                        .p_3()
                                        .rounded(theme.radius_md())
                                        .bg(theme.muted)
                                        .font_family(MONO)
                                        .text_xs()
                                        .line_height(px(18.))
                                        .text_color(theme.foreground)
                                        .child(code),
                                )
                            }),
                    )
                    .children(action)
                    .child(close)
                    // Older toasts' content hides while the stack is collapsed; their cards peek out.
                    .with_spring(
                        ("toast-reveal", id),
                        SpringAnimation::new(STACK_SPRING).to(expanded || depth == 0),
                        |this, phase| this.opacity(phase.interpolate_clamped(0.0, 1.0)),
                    );
                // The card's border and fill are on the clip around it (below), so a card cut
                // down to peek out of the stack keeps its rounded top.
                let card = div()
                    .id(("toast", id))
                    .flex_none()
                    .w_full()
                    .flex()
                    .p(px(15.0))
                    .text_color(theme.card_foreground)
                    .text_sm()
                    .line_height(px(20.0));

                let depth_f = depth as f32;
                let target_scale = if expanded { 1.0 } else { (1.0 - STEP_SCALE * depth_f).max(0.0) };
                let target_offset = if expanded {
                    expanded_offsets[depth]
                } else {
                    PEEK * depth_f + front_height * (1.0 - target_scale)
                };
                let target_height = if expanded || depth == 0 {
                    own_height
                } else {
                    front_height * target_scale
                };
                // Enter rises from 150% of the toast's height below its slot; a dismissed toast
                // sinks the same way.
                let rise = if leaving || depth == 0 { own_height * 1.5 * (1.0 - shown) } else { px(0.0) };

                // Outer: where the toast sits in the stack. Middle: its width (the scale).
                // Inner: its height, clipped to the front toast's while collapsed.
                div()
                    .absolute()
                    .right_0()
                    .bottom_0()
                    .w(WIDTH)
                    .flex()
                    .justify_center()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .justify_end()
                                    .overflow_hidden()
                                    .rounded(radius)
                                    .border_1()
                                    .border_color(theme.border)
                                    .bg(theme.card)
                                    // On the clip rather than the card, which it would cut off.
                                    .shadow_lg()
                                    // Toasts past the limit fade where they are; new and dismissed
                                    // ones slide, and a new one is always in front.
                                    .when(!leaving && depth > 0, |this| this.opacity(shown))
                                    .on_children_prepainted(move |bounds, window, cx| {
                                        // The card plus the clip's 1px border, top and bottom.
                                        let Some(measured) =
                                            bounds.first().map(|bounds| bounds.size.height + px(2.0))
                                        else {
                                            return;
                                        };
                                        if !cx.has_global::<ToastQueue>() {
                                            return;
                                        }
                                        let queue = cx.global_mut::<ToastQueue>();
                                        if let Some(motion) = queue.motion.get_mut(&id)
                                            && motion.height != Some(measured)
                                        {
                                            motion.height = Some(measured);
                                            window.refresh();
                                        }
                                    })
                                    .child(card.child(content))
                                    .with_spring(
                                        ("toast-height", id),
                                        SpringAnimation::new(STACK_SPRING).to(target_height),
                                        |this, height| this.h(height),
                                    ),
                            )
                            .with_spring(
                                ("toast-scale", id),
                                SpringAnimation::new(STACK_SPRING).to(target_scale),
                                |this, scale| this.w(WIDTH * scale),
                            ),
                    )
                    .with_spring(
                        ("toast-offset", id),
                        SpringAnimation::new(STACK_SPRING).to(target_offset),
                        move |this, offset| this.bottom(offset - rise),
                    )
            }));

        deferred(
            anchored()
                .anchor(Anchor::BottomRight)
                .position(point(viewport.width - margin, viewport.height - margin))
                .child(stack),
        )
        .with_priority(4)
    }
}
