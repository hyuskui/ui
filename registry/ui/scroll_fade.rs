use std::sync::Arc;

use gpui::{
    div, linear_color_stop, linear_gradient, prelude::*, px, AbsoluteLength, Along, AnyElement, App, Axis,
    DefiniteLength, ElementId, Hsla, Pixels, Refineable, ScrollHandle, StyleRefinement, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::scroll_area::{ScrollArea, ScrollAxis};

/// shadcn's default fade depth: 12% of the container…
const DEPTH: f32 = 0.12;
/// …capped at 40px.
const MAX_DEPTH: Pixels = px(40.0);
/// shadcn's `--scroll-fade-reveal`: the scroll distance over which an edge's fade eases in.
const REVEAL: Pixels = px(96.0);

/// One edge of a [`ScrollFade`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FadeEdge {
    Top,
    Bottom,
    Left,
    Right,
}

impl FadeEdge {
    fn axis(self) -> Axis {
        match self {
            FadeEdge::Top | FadeEdge::Bottom => Axis::Vertical,
            FadeEdge::Left | FadeEdge::Right => Axis::Horizontal,
        }
    }

    /// Whether the edge is where scrolling starts (top or left).
    fn is_start(self) -> bool {
        matches!(self, FadeEdge::Top | FadeEdge::Left)
    }

    fn index(self) -> usize {
        self as usize
    }
}

/// shadcn's `scroll-fade` utility: a scrolling region whose edges fade out where there's more
/// content to scroll to. At rest the top edge is crisp and the bottom fades; mid-scroll both
/// fade; at the end the bottom sharpens. Content that doesn't overflow doesn't fade.
///
/// It's a [`ScrollArea`] (same scrollbars, same `track_scroll`) sized like any div, e.g.
/// `ScrollFade::new("list").h(px(256.0)).border_1().child(items)`. It scrolls vertically and
/// fades both block edges, like `scroll-fade-y`; `horizontal()` is `scroll-fade-x`, and
/// `only(FadeEdge::Bottom)` is `scroll-fade-b`.
///
/// shadcn masks the scroller with `mask-image`, so the fade reveals whatever is behind it. GPUI
/// has no masks, so each edge is a gradient from a solid color to transparent laid over the
/// content: it fades to [`background`](Self::background), the theme's background unless you set
/// the surface the region sits on. The overlays take no pointer events.
#[derive(IntoElement)]
pub struct ScrollFade {
    id: ElementId,
    axis: Axis,
    only: Option<FadeEdge>,
    size: Option<DefiniteLength>,
    edge_sizes: [Option<DefiniteLength>; 4],
    reveal: Pixels,
    background: Option<Hsla>,
    enabled: bool,
    scrollbar: bool,
    handle: Option<ScrollHandle>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl ScrollFade {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            axis: Axis::Vertical,
            only: None,
            size: None,
            edge_sizes: [None; 4],
            reveal: REVEAL,
            background: None,
            enabled: true,
            scrollbar: true,
            handle: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Scrolls sideways and fades the left and right edges, like `scroll-fade-x`.
    pub fn horizontal(mut self) -> Self {
        self.axis = Axis::Horizontal;
        self
    }

    /// Fades one edge only, like `scroll-fade-t`/`-b`/`-l`/`-r`. Left and right scroll sideways.
    pub fn only(mut self, edge: FadeEdge) -> Self {
        self.only = Some(edge);
        self
    }

    /// How deep every edge fades, like `scroll-fade-<n>`: `px(96.0)` or a share of the region
    /// with `relative(0.15)`. Defaults to 12% of the region, capped at 40px.
    pub fn fade_size(mut self, size: impl Into<DefiniteLength>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// How deep one edge fades, like `scroll-fade-b-<n>`. Wins over `fade_size`.
    pub fn edge_size(mut self, edge: FadeEdge, size: impl Into<DefiniteLength>) -> Self {
        self.edge_sizes[edge.index()] = Some(size.into());
        self
    }

    /// The scroll distance over which an edge's fade eases in, like `--scroll-fade-reveal`.
    /// Defaults to 96px, whatever the fade's depth.
    pub fn reveal(mut self, reveal: impl Into<Pixels>) -> Self {
        self.reveal = reveal.into();
        self
    }

    /// The color the edges fade to: the surface behind the region, e.g. `theme.card` inside a
    /// card. Defaults to `theme.background`.
    pub fn background(mut self, background: impl Into<Hsla>) -> Self {
        self.background = Some(background.into());
        self
    }

    /// `false` keeps the edges crisp, like `scroll-fade-none`.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Whether the overlay scrollbar shows, as on [`ScrollArea::scrollbar`].
    pub fn scrollbar(mut self, scrollbar: bool) -> Self {
        self.scrollbar = scrollbar;
        self
    }

    /// Scrolls with your own handle, as on [`ScrollArea::track_scroll`]. Pass the same handle
    /// every frame.
    pub fn track_scroll(mut self, handle: &ScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
}

impl Styled for ScrollFade {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for ScrollFade {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ScrollFade {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let child_id = |name: &str| ElementId::NamedChild(Arc::new(self.id.clone()), name.into());
        // The fade reads the scroll position, so it keeps the handle the ScrollArea scrolls with.
        // Scrolling notifies the view, and so does the ScrollArea once layout tells it the
        // viewport and overflow, so each frame below sees the current position.
        let own_handle = self.handle;
        let handle = window
            .use_keyed_state(child_id("handle"), cx, |_, _| {
                own_handle.unwrap_or_else(ScrollHandle::new)
            })
            .read(cx)
            .clone();
        let axis = self.only.map_or(self.axis, FadeEdge::axis);
        let edges = match (self.only, axis) {
            (Some(edge), _) => vec![edge],
            (None, Axis::Vertical) => vec![FadeEdge::Top, FadeEdge::Bottom],
            (None, Axis::Horizontal) => vec![FadeEdge::Left, FadeEdge::Right],
        };

        let rem = window.rem_size();
        let viewport = handle.bounds().size.along(axis);
        let max = handle.max_offset().along(axis);
        let scrolled = -handle.offset().along(axis);
        let background = self.background.unwrap_or(cx.theme().background);
        // An overlay's outer corners follow the region's, inside its border, so they don't
        // paint over a rounded border.
        let length = |value: Option<AbsoluteLength>| value.map_or(px(0.0), |value| value.to_pixels(rem));
        let border = &self.style.border_widths;
        let border = [border.top, border.bottom, border.left, border.right].map(length);
        let border = border.into_iter().fold(px(0.0), Pixels::max);
        let radii = &self.style.corner_radii;
        let inner = |radius: Option<AbsoluteLength>| (length(radius) - border).max(px(0.0));
        let (top_left, top_right) = (inner(radii.top_left), inner(radii.top_right));
        let (bottom_left, bottom_right) = (inner(radii.bottom_left), inner(radii.bottom_right));

        let overlays = edges.into_iter().filter_map(|edge| {
            if !self.enabled || max <= px(0.0) || viewport <= px(0.0) {
                return None;
            }
            // How much content lies past this edge, eased in over `reveal`.
            let hidden = if edge.is_start() { scrolled } else { max - scrolled };
            let strength = (hidden / self.reveal.max(px(1.0))).clamp(0.0, 1.0);
            if strength <= 0.0 {
                return None;
            }
            let size = self.edge_sizes[edge.index()].or(self.size);
            let depth = match size {
                Some(size) => size.to_pixels(AbsoluteLength::Pixels(viewport), rem),
                None => (viewport * DEPTH).min(MAX_DEPTH),
            };
            // A gradient's angle points from its first stop to its last; 0 is up.
            let angle = match edge {
                FadeEdge::Top => 180.0,
                FadeEdge::Bottom => 0.0,
                FadeEdge::Left => 90.0,
                FadeEdge::Right => 270.0,
            };
            let fill = linear_gradient(
                angle,
                linear_color_stop(background.opacity(strength), 0.0),
                linear_color_stop(background.opacity(0.0), 1.0),
            );
            // No id or listeners: the overlay has no hitbox, so the pointer reaches the content.
            let overlay = div().absolute().bg(fill);
            Some(match edge {
                FadeEdge::Top => overlay
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(depth)
                    .rounded_tl(top_left)
                    .rounded_tr(top_right),
                FadeEdge::Bottom => overlay
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .h(depth)
                    .rounded_bl(bottom_left)
                    .rounded_br(bottom_right),
                FadeEdge::Left => overlay
                    .left_0()
                    .top_0()
                    .bottom_0()
                    .w(depth)
                    .rounded_tl(top_left)
                    .rounded_bl(bottom_left),
                FadeEdge::Right => overlay
                    .right_0()
                    .top_0()
                    .bottom_0()
                    .w(depth)
                    .rounded_tr(top_right)
                    .rounded_br(bottom_right),
            })
        });
        let overlays: Vec<_> = overlays.collect();

        let scroll_area = ScrollArea::new(child_id("viewport"))
            .axis(match axis {
                Axis::Vertical => ScrollAxis::Vertical,
                Axis::Horizontal => ScrollAxis::Horizontal,
            })
            .scrollbar(self.scrollbar)
            .track_scroll(&handle)
            .map(|this| match axis {
                Axis::Vertical => this.size_full(),
                // A sideways region is as tall as its content.
                Axis::Horizontal => this.w_full(),
            })
            .children(self.children);

        let mut root = div().relative().overflow_hidden();
        root.style().refine(&self.style);
        root.id(child_id("root")).child(scroll_area).children(overlays)
    }
}
