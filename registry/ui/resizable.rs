use std::rc::Rc;

use gpui::{
    canvas, div, prelude::*, px, Along, AnyElement, App, Axis, Bounds, CursorStyle, ElementId, EmptyView,
    Hsla, Pixels, Point, Window, HitboxBehavior
};

use crate::theme::ActiveTheme;
use crate::touch::{listen_for_drag, DragInput, DragState, MIN_TAP};

/// How far the grabbable area reaches past each side of the 1px divider.
const HIT_SLOP: Pixels = px(4.0);

type ResizeHandler = Rc<dyn Fn(&Vec<f32>, &mut Window, &mut App) + 'static>;
/// Moves handle `ix` to the pointer, given the group's bounds.
type ResizeTo = Rc<dyn Fn(usize, Point<Pixels>, Bounds<Pixels>, &mut Window, &mut App) + 'static>;

/// Drag payload: the group and the handle index. `on_drag_move` fires for every listener of
/// this type, so nested groups use the id to ignore each other's handles.
struct HandleDrag(ElementId, usize);

/// Panels laid out side by side (`Axis::Horizontal`) or stacked (`Axis::Vertical`) with
/// draggable dividers between them. The parent view owns `sizes`, in percent, and stores the
/// new sizes it receives in `on_resize`, so it can also persist or reset the layout.
#[derive(IntoElement)]
pub struct ResizablePanelGroup {
    id: ElementId,
    axis: Axis,
    panels: Vec<AnyElement>,
    sizes: Vec<f32>,
    min_size: f32,
    with_handle: bool,
    on_resize: Option<ResizeHandler>,
}

impl ResizablePanelGroup {
    pub fn new(id: impl Into<ElementId>, axis: Axis) -> Self {
        Self {
            id: id.into(),
            axis,
            panels: Vec::new(),
            sizes: Vec::new(),
            min_size: 10.0,
            with_handle: false,
            on_resize: None,
        }
    }

    pub fn panel(mut self, panel: impl IntoElement) -> Self {
        self.panels.push(panel.into_any_element());
        self
    }

    /// One percentage per panel. Missing or mismatched sizes fall back to an even split.
    pub fn sizes(mut self, sizes: impl IntoIterator<Item = f32>) -> Self {
        self.sizes = sizes.into_iter().collect();
        self
    }

    /// The smallest size, in percent, a drag can shrink a panel to.
    pub fn min_size(mut self, min_size: f32) -> Self {
        self.min_size = min_size.max(0.0);
        self
    }

    /// Draws a small grip on each divider, like shadcn's `withHandle`.
    pub fn with_handle(mut self, with_handle: bool) -> Self {
        self.with_handle = with_handle;
        self
    }

    /// Receives every panel's next size, in percent.
    pub fn on_resize(mut self, handler: impl Fn(&Vec<f32>, &mut Window, &mut App) + 'static) -> Self {
        self.on_resize = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ResizablePanelGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // A handle also drags with a finger; that needs the group's bounds for the math.
        let group_bounds = window.use_keyed_state((self.id.clone(), "bounds"), cx, |_, _| Bounds::default());
        let theme = cx.theme();
        let (border, radius) = (theme.border, theme.radius);
        let axis = self.axis;
        let count = self.panels.len();
        let sizes = if self.sizes.len() == count && self.sizes.iter().all(|s| s.is_finite() && *s >= 0.0) {
            self.sizes
        } else {
            vec![100.0 / count.max(1) as f32; count]
        };
        let cursor = match axis {
            Axis::Horizontal => CursorStyle::ResizeColumn,
            Axis::Vertical => CursorStyle::ResizeRow,
        };

        let min = self.min_size;
        let resize_to: Option<ResizeTo> = self.on_resize.clone().map(|on_resize| {
            let sizes = sizes.clone();
            Rc::new(move |ix: usize, position: Point<Pixels>, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
                if ix + 1 >= sizes.len() {
                    return;
                }
                let length = bounds.size.along(axis);
                if length <= px(0.0) {
                    return;
                }
                let total: f32 = sizes.iter().sum();
                let pointer = (position.along(axis) - bounds.origin.along(axis)) / length * total;
                let start: f32 = sizes[..ix].iter().sum();
                let pair = sizes[ix] + sizes[ix + 1];
                let min = min.min(pair / 2.0);
                let first = (pointer - start).clamp(min, pair - min);
                if (first - sizes[ix]).abs() < f32::EPSILON {
                    return;
                }
                let mut next = sizes.clone();
                next[ix] = first;
                next[ix + 1] = pair - first;
                on_resize(&next, window, cx);
            }) as ResizeTo
        });

        let mut children: Vec<AnyElement> = Vec::with_capacity(count * 2);
        for (ix, panel) in self.panels.into_iter().enumerate() {
            if ix > 0 {
                let finger = resize_to.clone().map(|resize_to| {
                    let drag = window.use_keyed_state((self.id.clone(), gpui::SharedString::from(format!("touch-handle-{ix}"))), cx, |_, _| DragState::default());
                    (resize_to, drag, group_bounds.clone())
                });
                children.push(handle(self.id.clone(), ix - 1, axis, self.with_handle, border, radius, finger));
            }
            // Growing from a zero basis in proportion to the sizes splits whatever space the
            // dividers leave, so the percentages hold at any group size.
            let panel_div = div()
                .flex_basis(px(0.0))
                .flex_grow(sizes[ix])
                .flex_shrink(1.0)
                .overflow_hidden()
                .map(|this| match axis {
                    Axis::Horizontal => this.min_w_0().h_full(),
                    Axis::Vertical => this.min_h_0().w_full(),
                })
                .child(panel);
            children.push(panel_div.into_any_element());
        }

        let id = self.id.clone();
        let measure = group_bounds.clone();
        div()
            .flex()
            .size_full()
            .when(axis == Axis::Vertical, |this| this.flex_col())
            .on_children_prepainted(move |bounds, _, cx| {
                // The group spans its first child to its last.
                if let (Some(first), Some(last)) = (bounds.first(), bounds.last()) {
                    let union = first.union(last);
                    measure.update(cx, |state, _| *state = union);
                }
            })
            .id(self.id)
            .when_some(resize_to, |this, resize_to| {
                this.on_drag_move::<HandleDrag>(move |event, window, cx| {
                    let HandleDrag(drag_id, ix) = event.drag(cx);
                    let ix = *ix;
                    if drag_id != &id {
                        return;
                    }
                    // The pointer leaves the thin divider mid-drag; keep the resize cursor anyway.
                    if cx.active_drag_cursor_style() != Some(cursor) {
                        cx.set_active_drag_cursor_style(cursor, window);
                    }
                    resize_to(ix, event.event.position, event.bounds, window, cx);
                })
            })
            .children(children)
    }
}

fn handle(
    group: ElementId,
    ix: usize,
    axis: Axis,
    with_grip: bool,
    border: Hsla,
    radius: Pixels,
    finger: Option<(ResizeTo, gpui::Entity<DragState>, gpui::Entity<Bounds<Pixels>>)>,
) -> AnyElement {
    let slop = HIT_SLOP;
    // How far past the mouse strip a finger's 44pt strip reaches.
    let finger_slop = px(MIN_TAP / 2.0) - HIT_SLOP;
    // nova's grip: a 4x24 bar in the border color, turned across a vertical group's handle.
    let grip = with_grip.then(|| {
        div()
            .flex_none()
            .rounded(radius)
            .bg(border)
            .map(|this| match axis {
                Axis::Horizontal => this.w(px(4.0)).h(px(24.0)),
                Axis::Vertical => this.w(px(24.0)).h(px(4.0)),
            })
    });

    // The divider itself is 1px; a wider invisible strip on top makes it easy to grab.
    let hit_area = div()
        .id(("resize-handle", ix))
        .absolute()
        .map(|this| match axis {
            Axis::Horizontal => this.top_0().bottom_0().left(-slop).right(-slop),
            Axis::Vertical => this.left_0().right_0().top(-slop).bottom(-slop),
        })
        .map(|this| match axis {
            Axis::Horizontal => this.cursor_col_resize(),
            Axis::Vertical => this.cursor_row_resize(),
        })
        .on_drag(HandleDrag(group, ix), move |_, _, _, cx| cx.new(|_| EmptyView))
        .children(finger.map(|(resize_to, drag, group_bounds)| {
            // A finger drag turns into scrolling unless the handle claims it. Fingers get a full
            // 44pt strip; the mouse keeps the narrow one above.
            canvas(
                |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                move |_, hitbox, window, _| {
                    listen_for_drag(
                        hitbox,
                        Vec::new(),
                        DragInput::Touch,
                        drag,
                        move |update, window, cx| {
                            let group = *group_bounds.read(cx);
                            resize_to(ix, update.position, group, window, cx);
                        },
                        window,
                    );
                },
            )
            .absolute()
            .map(|this| match axis {
                Axis::Horizontal => this.top_0().bottom_0().left(-finger_slop).right(-finger_slop),
                Axis::Vertical => this.left_0().right_0().top(-finger_slop).bottom(-finger_slop),
            })
        }));

    div()
        .relative()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .bg(border)
        .map(|this| match axis {
            Axis::Horizontal => this.w(px(1.0)).h_full(),
            Axis::Vertical => this.h(px(1.0)).w_full(),
        })
        .children(grip)
        .child(hit_area)
        .into_any_element()
}
