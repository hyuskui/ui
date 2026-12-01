use std::time::Duration;

use gpui::{
    div, prelude::*, Animation, AnimationExt, App, ElementId, Refineable, StyleRefinement, Window,
};

use crate::theme::ActiveTheme;

/// Tailwind's `animate-pulse`: `pulse 2s cubic-bezier(0.4, 0, 0.6, 1) infinite`.
const PULSE: Duration = Duration::from_secs(2);
/// The opacity at the `50%` keyframe; the loop starts and ends fully opaque.
const PULSE_LOW: f32 = 0.5;

/// A pulsing placeholder shown while content loads. Size and shape it like any div:
/// `Skeleton::new("avatar").size(px(48.0)).rounded_full()`.
#[derive(IntoElement)]
pub struct Skeleton {
    id: ElementId,
    style: StyleRefinement,
}

impl Skeleton {
    /// Each skeleton needs its own id: GPUI keys the pulse animation by it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for Skeleton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Skeleton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let mut block = div().flex_none().rounded(theme.radius_md()).bg(theme.muted);
        // Caller styles go on top of the defaults, so `.rounded_full()` wins over the radius.
        block.style().refine(&self.style);

        block.with_animation(
            self.id,
            // Synced so every skeleton on screen pulses together, like CSS `animate-pulse`.
            Animation::new(PULSE).repeat_synced().with_easing(pulse),
            |block, opacity| block.opacity(opacity),
        )
    }
}

/// Opacity over one loop: 1 to 0.5 and back. CSS applies the timing function to each keyframe
/// segment separately, so the curve runs once per half. Reduced motion holds the loop at its
/// start, which is fully opaque, as Tailwind's pulse is between loops.
fn pulse(delta: f32) -> f32 {
    let (half, falling) =
        if delta < 0.5 { (delta * 2.0, true) } else { (delta * 2.0 - 1.0, false) };
    let eased = pulse_timing(half);
    if falling {
        1.0 - (1.0 - PULSE_LOW) * eased
    } else {
        PULSE_LOW + (1.0 - PULSE_LOW) * eased
    }
}

/// `cubic-bezier(0.4, 0, 0.6, 1)` at progress `x`: solves the curve's x for its parameter by
/// bisection (x is monotonic for these control points), then returns its y.
fn pulse_timing(x: f32) -> f32 {
    const X1: f32 = 0.4;
    const X2: f32 = 0.6;
    let bezier = |t: f32, p1: f32, p2: f32| {
        let u = 1.0 - t;
        3.0 * u * u * t * p1 + 3.0 * u * t * t * p2 + t * t * t
    };
    let x = x.clamp(0.0, 1.0);
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    for _ in 0..20 {
        let mid = (lo + hi) / 2.0;
        if bezier(mid, X1, X2) < x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    // y's control points are 0 and 1.
    bezier((lo + hi) / 2.0, 0.0, 1.0)
}
