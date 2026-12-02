use std::rc::Rc;

use gpui::{
    anchored, canvas, deferred, div, point, prelude::*, px, Anchor, AnyElement, App, Bounds, ElementId,
    FocusHandle, MouseButton, Pixels, Point, SharedString, Window,
};

use crate::ui::dropdown_menu::{
    menu_panel, panel_keys, HostWait, MenuStyle, MenuEntry, MenuItem, MenuKind, Submenu, SubmenuTracker,
    MENU_TRANSITION,
};
use crate::ui::popover::{animate_overlay, Presence, Side, SLIDE_IN};

type OpenChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// A menu that opens at the pointer when the trigger area is right-clicked.
/// The parent view owns `open`.
#[derive(IntoElement)]
pub struct ContextMenu {
    id: ElementId,
    open: bool,
    trigger: Option<AnyElement>,
    entries: Vec<MenuEntry>,
    side: Side,
    width: Option<Pixels>,
    on_open_change: Option<OpenChangeHandler>,
}

/// `min-w-36`: the menu fits its rows but is never narrower than this.
const MIN_WIDTH: Pixels = px(144.0);
/// Base UI's `alignOffset`: the menu starts this far along from the pointer.
const ALIGN_OFFSET: Pixels = px(4.0);

/// The right-click position belongs to the gesture, not the app, so it is kept here alongside
/// the focus handle Escape needs.
struct ContextMenuState {
    /// Where the right click landed, relative to the area, so the menu stays under it if a host
    /// grows the frame and the area moves.
    position: Point<Pixels>,
    /// The area's bounds from the last frame.
    area: Option<Bounds<Pixels>>,
    host: HostWait,
    focus: FocusHandle,
    was_open: bool,
    submenus: Rc<SubmenuTracker>,
    /// Keeps the menu up while it animates out.
    presence: Presence,
}

impl ContextMenu {
    pub fn new(id: impl Into<ElementId>, open: bool) -> Self {
        Self {
            id: id.into(),
            open,
            trigger: None,
            entries: Vec::new(),
            side: Side::Right,
            width: None,
            on_open_change: None,
        }
    }

    /// Which side of the pointer the menu opens on. To its right by default.
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// A fixed width for the menu. By default it fits its rows, and is at least 144px wide.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// The area that opens the menu on right-click.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    pub fn item(mut self, item: MenuItem) -> Self {
        self.entries.push(MenuEntry::Item(item));
        self
    }

    /// A non-interactive heading.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.entries.push(MenuEntry::Label(label.into()));
        self
    }

    pub fn separator(mut self) -> Self {
        self.entries.push(MenuEntry::Separator);
        self
    }

    /// A row that opens a nested menu to the right on hover.
    pub fn submenu(mut self, submenu: Submenu) -> Self {
        self.entries.push(MenuEntry::Submenu(submenu));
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

impl RenderOnce for ContextMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let open = self.open;
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| ContextMenuState {
            position: point(px(0.0), px(0.0)),
            area: None,
            host: HostWait::default(),
            focus: cx.focus_handle(),
            was_open: false,
            submenus: Rc::default(),
            presence: Presence::default(),
        });
        let (position, focus, just_opened, submenus, frame, marked) = state.update(cx, |state, cx| {
            let just_opened = open && !state.was_open;
            state.was_open = open;
            // Reset on opening rather than closing, so an open submenu fades out with the menu.
            if just_opened {
                state.submenus.reset();
            }
            let waiting = state.host.waiting(open, window, cx);
            let frame = state.presence.update(open && !waiting, MENU_TRANSITION, window, cx);
            state.host.set_visible(frame.visible());
            let origin = state.area.map_or(point(px(0.0), px(0.0)), |area| area.origin);
            // Counts as an overlay while waiting too, since that is what grows the frame.
            let marked = frame.visible() || waiting;
            (origin + state.position, state.focus.clone(), just_opened, state.submenus.clone(), frame, marked)
        });
        if marked {
            crate::theme::mark_overlay(cx);
        }
        if just_opened {
            // Deferred content joins the dispatch tree a frame late; Zed's menus wait two frames.
            let focus = focus.clone();
            window.on_next_frame(move |window, _| {
                window.on_next_frame(move |window, cx| window.focus(&focus, cx));
            });
        }

        let on_open_change = self.on_open_change;
        let side = self.side;

        let menu = frame.visible().then(|| {
            let close = on_open_change.clone();
            let keys = panel_keys(submenus.clone(), on_open_change.clone(), None, None);
            let close_guard = submenus.clone();
            let panel = menu_panel(MenuStyle::Nova, MenuKind::Context, self.entries, on_open_change.clone(), submenus, cx)
                // A menu animating out no longer blocks the page or answers to the pointer.
                .when(open, |this| this.occlude())
                .track_focus(&focus)
                .map(|this| match self.width {
                    Some(width) => this.w(width),
                    None => this.min_w(MIN_WIDTH),
                })
                .when(open, |this| {
                    this.on_mouse_down_out(move |event, window, cx| {
                        // A submenu hangs outside this panel, so a click in it isn't outside the menu.
                        if close_guard.contains(event.position) {
                            return;
                        }
                        if let Some(close) = &close {
                            close(&false, window, cx);
                        }
                    })
                    .on_key_down(keys)
                });
            // The pointer is the anchor: the menu sits on `side` of it, shifted along by the
            // align offset, and slides in from the pointer.
            let (anchor, offset) = match side {
                Side::Right => (Anchor::TopLeft, point(px(0.0), ALIGN_OFFSET)),
                Side::Left => (Anchor::TopRight, point(px(0.0), ALIGN_OFFSET)),
                Side::Bottom => (Anchor::TopLeft, point(ALIGN_OFFSET, px(0.0))),
                Side::Top => (Anchor::BottomLeft, point(ALIGN_OFFSET, px(0.0))),
            };
            let panel = animate_overlay(panel, side, frame, SLIDE_IN);
            deferred(
                anchored()
                    // The default fit mode flips the menu to the other side of the cursor
                    // instead of sliding it under the pointer.
                    .anchor(anchor)
                    .position(position + offset)
                    .child(panel),
            )
            .with_priority(1)
        });

        let handler = on_open_change;
        // On touch a held finger opens the menu where it rests, as right-click does with a mouse.
        let long_press = {
            let (state, handler) = (state.clone(), handler.clone());
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    crate::touch::listen_for_touch_long_press(
                        bounds,
                        move |position, window, cx| {
                            state.update(cx, |state, _| {
                                let origin = state.area.map_or(point(px(0.0), px(0.0)), |area| area.origin);
                                state.position = position - origin;
                            });
                            if let Some(handler) = &handler {
                                handler(&true, window, cx);
                            }
                            window.refresh();
                        },
                        window,
                    );
                },
            )
            .absolute()
            .inset_0()
        };
        let area_state = state.clone();
        div()
            .on_children_prepainted(move |bounds, _, cx| {
                // The area is the trigger content; its first child's bounds stand in for it.
                area_state.update(cx, |state, cx| {
                    let first = bounds.first().copied();
                    if state.area != first {
                        state.area = first;
                        cx.notify();
                    }
                });
            })
            .id(self.id)
            .on_mouse_down(MouseButton::Right, move |event, window, cx| {
                state.update(cx, |state, _| {
                    let origin = state.area.map_or(point(px(0.0), px(0.0)), |area| area.origin);
                    state.position = event.position - origin;
                });
                if let Some(handler) = &handler {
                    handler(&true, window, cx);
                }
                // A menu that was already open must move to the new click, so force a redraw.
                window.refresh();
            })
            .relative()
            .children(self.trigger)
            .child(long_press)
            .children(menu)
    }
}
