use std::rc::Rc;

use gpui::{
    anchored, deferred, div, point, prelude::*, px, AnyElement, App, ElementId, FocusHandle,
    MouseButton, Pixels, Point, SharedString, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::dropdown_menu::{menu_list_with_submenus, MenuEntry, MenuItem, Submenu, SubmenuTracker};
use crate::ui::popover::{animate_overlay, Presence, Side, Transition, SLIDE_IN};

type OpenChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// A menu that opens at the pointer when the trigger area is right-clicked.
/// The parent view owns `open`.
#[derive(IntoElement)]
pub struct ContextMenu {
    id: ElementId,
    open: bool,
    trigger: Option<AnyElement>,
    entries: Vec<MenuEntry>,
    on_open_change: Option<OpenChangeHandler>,
}

/// The right-click position belongs to the gesture, not the app, so it is kept here alongside
/// the focus handle Escape needs.
struct ContextMenuState {
    position: Point<Pixels>,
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
            on_open_change: None,
        }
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
            focus: cx.focus_handle(),
            was_open: false,
            submenus: Rc::default(),
            presence: Presence::default(),
        });
        let (position, focus, just_opened, submenus, frame) = state.update(cx, |state, cx| {
            let just_opened = open && !state.was_open;
            state.was_open = open;
            // Reset on opening rather than closing, so an open submenu fades out with the menu.
            if just_opened {
                state.submenus.reset();
            }
            let frame = state.presence.update(open, Transition::POPOVER, window, cx);
            (state.position, state.focus.clone(), just_opened, state.submenus.clone(), frame)
        });
        if just_opened {
            // Deferred content joins the dispatch tree a frame late; Zed's menus wait two frames.
            let focus = focus.clone();
            window.on_next_frame(move |window, _| {
                window.on_next_frame(move |window, cx| window.focus(&focus, cx));
            });
        }

        let theme = cx.theme();
        let on_open_change = self.on_open_change;

        let menu = frame.visible().then(|| {
            let close = on_open_change.clone();
            let escape = on_open_change.clone();
            let close_guard = submenus.clone();
            // A menu animating out no longer blocks the page or answers to the pointer.
            let panel = div()
                .when(open, |this| this.occlude())
                .track_focus(&focus)
                .min_w(px(192.0))
                .rounded(theme.radius)
                .border_1()
                .border_color(theme.border)
                .bg(theme.background)
                .text_color(theme.foreground)
                .shadow_md()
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
                    .on_key_down(move |event, window, cx| {
                        if event.keystroke.key == "escape" {
                            if let Some(escape) = &escape {
                                escape(&false, window, cx);
                            }
                            cx.stop_propagation();
                        }
                    })
                })
                .child(menu_list_with_submenus(self.entries, on_open_change.clone(), submenus, cx));
            // Radix opens a context menu on the pointer's right, so it slides in from the left.
            let panel = animate_overlay(panel, Side::Right, frame, SLIDE_IN);
            deferred(
                anchored()
                    // The default fit mode flips the menu to the other side of the cursor
                    // instead of sliding it under the pointer.
                    .position(position)
                    .child(panel),
            )
            .with_priority(1)
        });

        let handler = on_open_change;
        div()
            .id(self.id)
            .on_mouse_down(MouseButton::Right, move |event, window, cx| {
                state.update(cx, |state, _| state.position = event.position);
                if let Some(handler) = &handler {
                    handler(&true, window, cx);
                }
                // A menu that was already open must move to the new click, so force a redraw.
                window.refresh();
            })
            .children(self.trigger)
            .children(menu)
    }
}
