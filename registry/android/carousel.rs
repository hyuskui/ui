use std::rc::Rc;

use gpui::{
    canvas, div, prelude::*, px, AnyElement, App, ElementId, Hsla, Pixels, ScrollEvent, ScrollSource,
    TouchPhase, Window,
};

use crate::android::kit::{clock, listen_for_drag, DragInput, DragPhase, DragState, Motion};

type SelectHandler = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

const PADDING: f32 = 16.0;
const GAP: f32 = 8.0;
const SMALL: f32 = 56.0;
const RADIUS: f32 = 28.0;

#[derive(Default)]
struct Pan {
    active: bool,
    ignored: bool,
    from: f32,
    moved: f32,
    velocity: f32,
    last: Option<std::time::Duration>,
}

struct CarouselState {
    /// How far the carousel has scrolled, in pixels: one large item and a gap per item.
    offset: Motion,
    width: f32,
    pan: Pan,
    mouse_from: f32,
}

/// Material's multi-browse carousel: a large item at the start, a medium one and a sliver of a
/// small one after it. Swiping moves them along, each growing as it nears the start and shrinking
/// as it leaves, and lets go on the nearest item. Tap an item to open it (`on_select`).
///
/// Each item is a tile: a fill with 28dp corners and content on it. Content is laid out at the large
/// size and masked, so as a tile shrinks its middle stays in view. GPUI clips to a rectangle, so
/// an image that covers the whole tile needs its own 28dp corners.
#[derive(IntoElement)]
pub struct Carousel {
    id: ElementId,
    items: Vec<(Hsla, AnyElement)>,
    height: Pixels,
    on_select: Option<SelectHandler>,
}

impl Carousel {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), items: Vec::new(), height: px(205.0), on_select: None }
    }

    /// A tile filled with `fill`, with `content` on it.
    pub fn item(mut self, fill: impl Into<Hsla>, content: impl IntoElement) -> Self {
        self.items.push((fill.into(), content.into_any_element()));
        self
    }

    /// The items' height. 205dp by default.
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = height;
        self
    }

    pub fn on_select(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

/// The large, medium and small widths for a carousel `width` wide.
fn sizes(width: f32) -> (f32, f32, f32) {
    let available = (width - 2.0 * PADDING).max(0.0);
    let small = SMALL.min(available / 4.0);
    let large = available * 0.495;
    let medium = (available - large - small - 2.0 * GAP).max(small);
    (large, medium, small)
}

/// Where each item sits and how wide it is, for a scroll of `offset` pixels: (x, width) per item,
/// `None` once it has left at the start.
fn layout(count: usize, width: f32, offset: f32) -> Vec<Option<(f32, f32)>> {
    let (large, medium, small) = sizes(width);
    let step = large + GAP;
    let position = (offset / step).max(0.0);
    let first = position.floor() as usize;
    let t = position - first as f32;
    let lerp = |a: f32, b: f32| a + (b - a) * t;
    let end = width - PADDING;
    let mut out = vec![None; count];
    if first >= count {
        return out;
    }
    // The item after the leaving one moves from the medium place to the start; the leaving one
    // shrinks to the small size on its way out past the edge.
    let next_x = PADDING + (1.0 - t) * step;
    let leaving_width = lerp(large, small);
    out[first] = Some((next_x - lerp(GAP, PADDING) - leaving_width, leaving_width));
    let mut x = next_x;
    for (rel, slot) in out.iter_mut().enumerate().skip(first + 1).map(|(ix, slot)| (ix - first, slot)) {
        let w = match rel {
            1 => lerp(medium, large),
            2 => lerp(small, medium),
            _ => small,
        };
        *slot = Some((x, w));
        x += w + GAP;
        if x > width {
            break;
        }
    }
    // Near the end there's nothing to fill the small place: the last item takes the room.
    if let Some(Some((x, w))) = out.last_mut() {
        if *x + *w < end {
            *w = end - *x;
        }
    }
    out
}

/// The scroll at which the second-to-last item reaches the start: further would leave a gap.
fn max_offset(count: usize, width: f32) -> f32 {
    let (large, ..) = sizes(width);
    count.saturating_sub(2) as f32 * (large + GAP)
}

impl RenderOnce for Carousel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| CarouselState {
            offset: Motion::new(0.0),
            width: 0.0,
            pan: Pan::default(),
            mouse_from: 0.0,
        });
        let drag = window.use_keyed_state((self.id.clone(), "drag"), cx, |_, _| DragState::default());
        let now = clock(cx);
        let count = self.items.len();
        let (offset, width, moving) = state.update(cx, |state, _| {
            let moving = state.offset.tick(now);
            (state.offset.value(), state.width, moving)
        });
        if moving {
            window.request_animation_frame();
        }
        let (large, ..) = sizes(width);
        let step = large + GAP;

        // Lets go toward the item the fling points at, one item at most past the nearest.
        let release = move |state: &mut CarouselState, velocity: f32| {
            let limit = max_offset(count, state.width);
            let here = state.offset.value();
            let nearest = (here / step).round();
            let thrown = ((here - velocity * 0.15) / step).round().clamp(nearest - 1.0, nearest + 1.0);
            let target = (thrown * step).clamp(0.0, limit);
            state.offset.release(target, -velocity);
        };
        let follow = move |state: &mut CarouselState, to: f32, velocity: f32| {
            let limit = max_offset(count, state.width);
            // Past either end it drags at a third of the finger's speed.
            let to = if to < 0.0 { to / 3.0 } else if to > limit { limit + (to - limit) / 3.0 } else { to };
            state.offset.follow(to, -velocity);
        };

        let pan_state = state.clone();
        let on_pan = move |event: &ScrollEvent, window: &mut Window, cx: &mut App| {
            let delta = event.delta.pixel_delta(px(20.0));
            let (dx, dy) = (delta.x.as_f32(), delta.y.as_f32());
            let now = clock(cx);
            let handled = pan_state.update(cx, |state, _| {
                if event.source != ScrollSource::Touch {
                    // A trackpad or a sideways wheel scrolls, then settles on an item.
                    if dx.abs() <= dy.abs() {
                        return false;
                    }
                    let to = state.offset.value() - dx;
                    state.offset.jump(to.clamp(0.0, max_offset(count, state.width)));
                    release(state, 0.0);
                    return true;
                }
                if event.touch_phase == TouchPhase::Started {
                    state.pan = Pan { from: state.offset.value(), ..Default::default() };
                }
                if state.pan.ignored {
                    return false;
                }
                if !state.pan.active {
                    if dx.abs() + dy.abs() < 0.5 {
                        return false;
                    }
                    if dy.abs() > dx.abs() {
                        // A vertical swipe scrolls the page instead.
                        state.pan.ignored = true;
                        return false;
                    }
                    state.pan.active = true;
                }
                let pan = &mut state.pan;
                pan.moved += dx;
                if dx.abs() > 0.5 {
                    if let Some(last) = pan.last {
                        let dt = now.saturating_sub(last).as_secs_f32();
                        if dt > 0.004 {
                            pan.velocity = dx / dt;
                        }
                    }
                    pan.last = Some(now);
                }
                let (from, moved, velocity) = (pan.from, pan.moved, pan.velocity);
                if matches!(event.touch_phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                    state.pan = Pan { ignored: true, ..Default::default() };
                    release(state, velocity);
                } else {
                    follow(state, from - moved, velocity);
                }
                true
            });
            if handled {
                cx.stop_propagation();
                window.refresh();
            }
        };

        let measure_state = state.clone();
        let mouse_state = state.clone();
        // Plain bounds rather than a hitbox: the items cover the whole area, and a drag starts on them.
        let mouse_drag = canvas(
            |_, _, _| {},
            move |bounds, _, window, cx| {
                let width = bounds.size.width.as_f32();
                if measure_state.read(cx).width != width {
                    measure_state.update(cx, |state, _| state.width = width);
                    window.refresh();
                }
                let state = mouse_state.clone();
                listen_for_drag(
                    bounds,
                    Vec::new(),
                    DragInput::Mouse,
                    drag.clone(),
                    move |update, window, cx| {
                        let dx = update.offset.x.as_f32();
                        state.update(cx, |state, _| match update.phase {
                            DragPhase::Start => {
                                state.mouse_from = state.offset.value();
                                follow(state, state.mouse_from - dx, 0.0);
                            }
                            DragPhase::Move => follow(state, state.mouse_from - dx, update.velocity.x),
                            DragPhase::End => release(state, update.velocity.x),
                        });
                        window.refresh();
                    },
                    window,
                );
            },
        )
        .absolute()
        .inset_0();

        let on_select = self.on_select;
        let height = self.height;
        let places = layout(count, width.max(1.0), offset);
        let items = self.items.into_iter().zip(places).enumerate().filter_map(|(ix, ((fill, item), place))| {
            let (x, w) = place?;
            // The next tile waits past the end padding until a swipe brings it in.
            if x >= width - PADDING - 0.5 || x + w < 0.0 {
                return None;
            }
            let on_select = on_select.clone();
            Some(
                div()
                    .id(ix)
                    .absolute()
                    .top_0()
                    .left(px(x))
                    .w(px(w))
                    .h(height)
                    .rounded(px(RADIUS))
                    .bg(fill)
                    .overflow_hidden()
                    .cursor_pointer()
                    .child(
                        // Laid out at the large size and centered in the mask.
                        div().absolute().top_0().left(px((w - large) / 2.0)).w(px(large)).h(height).child(item),
                    )
                    .when_some(on_select, |this, handler| this.on_click(move |_, window, cx| handler(&ix, window, cx))),
            )
        });

        div()
            .id(self.id)
            .relative()
            .w_full()
            .h(height)
            .overflow_hidden()
            .on_scroll(on_pan)
            .child(mouse_drag)
            .children(items)
    }
}
