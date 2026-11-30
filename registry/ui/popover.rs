use std::rc::Rc;

use gpui::{
    anchored, deferred, div, point, prelude::*, px, Anchor, AnyElement, App, Bounds, ElementId,
    FocusHandle, Pixels, Point, Window,
};

use crate::theme::ActiveTheme;

/// Which side of the trigger the content opens on.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum Side {
    Top,
    #[default]
    Bottom,
    Left,
    Right,
}

/// How the content lines up with the trigger along that side.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum Align {
    Start,
    #[default]
    Center,
    End,
}

/// Gap between trigger and content, like Radix's `sideOffset`.
const SIDE_OFFSET: Pixels = px(4.0);
/// Content never touches the window edge.
const WINDOW_MARGIN: Pixels = px(8.0);

/// The content's corner, the trigger corner it sits on, and the gap between them.
/// `anchored().attach(..)` flips both to the opposite side when the preferred one has no room.
pub fn placement(side: Side, align: Align) -> (Anchor, Anchor, Point<Pixels>) {
    use Anchor::*;
    match (side, align) {
        (Side::Bottom, Align::Start) => (TopLeft, BottomLeft, point(px(0.0), SIDE_OFFSET)),
        (Side::Bottom, Align::Center) => (TopCenter, BottomCenter, point(px(0.0), SIDE_OFFSET)),
        (Side::Bottom, Align::End) => (TopRight, BottomRight, point(px(0.0), SIDE_OFFSET)),
        (Side::Top, Align::Start) => (BottomLeft, TopLeft, point(px(0.0), -SIDE_OFFSET)),
        (Side::Top, Align::Center) => (BottomCenter, TopCenter, point(px(0.0), -SIDE_OFFSET)),
        (Side::Top, Align::End) => (BottomRight, TopRight, point(px(0.0), -SIDE_OFFSET)),
        (Side::Right, Align::Start) => (TopLeft, TopRight, point(SIDE_OFFSET, px(0.0))),
        (Side::Right, Align::Center) => (LeftCenter, RightCenter, point(SIDE_OFFSET, px(0.0))),
        (Side::Right, Align::End) => (BottomLeft, BottomRight, point(SIDE_OFFSET, px(0.0))),
        (Side::Left, Align::Start) => (TopRight, TopLeft, point(-SIDE_OFFSET, px(0.0))),
        (Side::Left, Align::Center) => (RightCenter, LeftCenter, point(-SIDE_OFFSET, px(0.0))),
        (Side::Left, Align::End) => (BottomRight, BottomLeft, point(-SIDE_OFFSET, px(0.0))),
    }
}

/// Focuses `focus` once the deferred content is part of the dispatch tree, so it receives Escape.
/// Deferred elements are linked into the tree a frame late; Zed's popover menus wait two frames too.
pub fn focus_when_mounted(focus: FocusHandle, window: &Window) {
    window.on_next_frame(move |window, _| {
        window.on_next_frame(move |window, cx| window.focus(&focus, cx));
    });
}

type OpenChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// Floating content anchored to a trigger. The parent view owns `open`; clicking the trigger,
/// clicking outside, or pressing Escape asks it to change through `on_open_change`.
#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    open: bool,
    trigger: Option<AnyElement>,
    children: Vec<AnyElement>,
    side: Side,
    align: Align,
    width: Pixels,
    padded: bool,
    on_open_change: Option<OpenChangeHandler>,
}

/// GPUI only knows where the trigger is after layout, so its bounds from the last frame are kept
/// to attach the content. The focus handle has to outlive a frame for Escape to reach the content.
struct PopoverState {
    trigger_bounds: Option<Bounds<Pixels>>,
    focus: FocusHandle,
    was_open: bool,
}

impl Popover {
    pub fn new(id: impl Into<ElementId>, open: bool) -> Self {
        Self {
            id: id.into(),
            open,
            trigger: None,
            children: Vec::new(),
            side: Side::default(),
            align: Align::default(),
            width: px(288.0),
            padded: true,
            on_open_change: None,
        }
    }

    /// The element that toggles the popover when clicked.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = width.into();
        self
    }

    /// Menus draw their own row padding, so they turn the content padding off.
    pub fn padded(mut self, padded: bool) -> Self {
        self.padded = padded;
        self
    }

    /// Receives the *next* open value.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for Popover {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let open = self.open;
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| PopoverState {
            trigger_bounds: None,
            focus: cx.focus_handle(),
            was_open: false,
        });
        let (trigger_bounds, focus, just_opened) = state.update(cx, |state, _| {
            let just_opened = open && !state.was_open;
            state.was_open = open;
            (state.trigger_bounds, state.focus.clone(), just_opened)
        });
        if just_opened {
            focus_when_mounted(focus.clone(), window);
        }

        let theme = cx.theme();
        let on_open_change = self.on_open_change;

        let trigger = self.trigger.map(|trigger| {
            let handler = on_open_change.clone();
            div()
                .id("popover-trigger")
                .when_some(handler, |this, handler| {
                    this.on_click(move |_, window, cx| handler(&!open, window, cx))
                })
                .child(trigger)
        });

        let content = trigger_bounds.filter(|_| open).map(|bounds| {
            let (anchor, corner, offset) = placement(self.side, self.align);
            let close = on_open_change.clone();
            let escape = on_open_change.clone();
            let panel = div()
                .occlude()
                .track_focus(&focus)
                .w(self.width)
                .rounded(theme.radius)
                .border_1()
                .border_color(theme.border)
                .bg(theme.background)
                .text_color(theme.foreground)
                .text_sm()
                .shadow_md()
                .when(self.padded, |this| this.p(px(16.0)))
                // Mousedown on the trigger is left to its click handler, or it would close
                // here and reopen on mouseup.
                .on_mouse_down_out(move |event, window, cx| {
                    if !bounds.contains(&event.position) {
                        if let Some(close) = &close {
                            close(&false, window, cx);
                        }
                    }
                })
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "escape" {
                        if let Some(escape) = &escape {
                            escape(&false, window, cx);
                        }
                        cx.stop_propagation();
                    }
                })
                .children(self.children);
            deferred(
                anchored()
                    .attach(bounds, corner)
                    .anchor(anchor)
                    .offset(offset)
                    .snap_to_window_with_margin(WINDOW_MARGIN)
                    .child(panel),
            )
            .with_priority(1)
        });

        div()
            .flex()
            .on_children_prepainted(move |bounds, _, cx| {
                state.update(cx, |state, cx| {
                    let first = bounds.first().copied();
                    if state.trigger_bounds != first {
                        state.trigger_bounds = first;
                        cx.notify();
                    }
                });
            })
            .id(self.id)
            .children(trigger)
            .children(content)
    }
}
