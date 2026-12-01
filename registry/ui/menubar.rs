use std::{rc::Rc, sync::Arc};

use gpui::{div, prelude::*, px, App, ElementId, FocusHandle, FontWeight, Pixels, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::dropdown_menu::{DropdownMenu, MenuEntry, MenuItem, MenuKind, Submenu};
use crate::ui::popover::{Align, Side};

type OpenChangeHandler = Rc<dyn Fn(&Option<usize>, &mut Window, &mut App) + 'static>;

/// Base UI's `sideOffset` and `alignOffset` for menubar content: it opens 8px below its
/// trigger and 4px to its left, lining up with the bar's outer edge.
const SIDE_OFFSET: Pixels = px(8.0);
const ALIGN_OFFSET: Pixels = px(-4.0);

/// One top-level menu: its trigger label and the rows it opens.
pub struct MenubarMenu {
    label: SharedString,
    width: Option<Pixels>,
    entries: Vec<MenuEntry>,
}

impl MenubarMenu {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            width: None,
            entries: Vec::new(),
        }
    }

    /// A fixed width for the menu. By default it is as wide as its trigger, and at least 144px.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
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
}

/// A horizontal bar of menus, like a desktop app's File / Edit / View. The parent view owns
/// which menu is open. Once one is open, hovering another trigger switches to it.
#[derive(IntoElement)]
pub struct Menubar {
    id: ElementId,
    open: Option<usize>,
    width: Option<Pixels>,
    menus: Vec<MenubarMenu>,
    on_open_change: Option<OpenChangeHandler>,
}

impl Menubar {
    pub fn new(id: impl Into<ElementId>, open: Option<usize>) -> Self {
        Self {
            id: id.into(),
            open,
            width: None,
            menus: Vec::new(),
            on_open_change: None,
        }
    }

    pub fn menu(mut self, menu: MenubarMenu) -> Self {
        self.menus.push(menu);
        self
    }

    /// A fixed width for the bar. By default it fits its triggers.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Receives the index of the menu to open next, or `None` to close.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(&Option<usize>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

/// One focus handle per trigger and which trigger is the bar's tab stop: roving focus, so Tab
/// enters and leaves the bar in one step and Left and Right move along it.
struct MenubarState {
    triggers: Vec<FocusHandle>,
    active: usize,
}

impl RenderOnce for Menubar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let count = self.menus.len();
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| MenubarState {
            triggers: Vec::new(),
            active: 0,
        });
        let (triggers, active) = state.update(cx, |state, cx| {
            while state.triggers.len() < count {
                state.triggers.push(cx.focus_handle());
            }
            // An open menu's trigger becomes the tab stop, as a focused one does below.
            if let Some(open) = self.open.filter(|open| *open < count) {
                state.active = open;
            }
            state.active = state.active.min(count.saturating_sub(1));
            (state.triggers.clone(), state.active)
        });
        let theme = cx.theme();
        let (muted, border) = (theme.muted, theme.border);
        let (radius, trigger_radius) = (theme.radius_lg(), theme.radius_sm());
        let open = self.open;
        let group = Arc::new(self.id.clone());
        let on_open_change = self.on_open_change;
        let steps = count as isize;

        let menus: Vec<_> = self
            .menus
            .into_iter()
            .enumerate()
            .map(|(ix, menu)| {
                let is_open = open == Some(ix);
                let hover = on_open_change.clone();

                // `rounded-sm px-1.5 py-[2px] text-sm font-medium`, `bg-muted` on hover and
                // while open.
                let trigger = div()
                    .id(("menubar-trigger", ix))
                    .flex()
                    .items_center()
                    .px(px(6.0))
                    .py(px(2.0))
                    .rounded(trigger_radius)
                    .text_sm()
                    .line_height(px(20.0))
                    .font_weight(FontWeight::MEDIUM)
                    .when(is_open, |this| this.bg(muted))
                    .hover(move |style| style.bg(muted))
                    // Radix menubar behavior: while any menu is open, pointing at another
                    // trigger opens that one instead.
                    .when_some(hover.filter(|_| open.is_some() && !is_open), |this, handler| {
                        this.on_hover(move |hovered, window, cx| {
                            if *hovered {
                                handler(&Some(ix), window, cx);
                            }
                        })
                    })
                    .child(menu.label);

                DropdownMenu::new(ElementId::NamedChild(group.clone(), format!("menu-{ix}").into()), is_open)
                    .styled(MenuKind::Menubar, SIDE_OFFSET, ALIGN_OFFSET)
                    .trigger_keys(triggers[ix].clone().tab_stop(ix == active), {
                        let triggers = triggers.clone();
                        let state = state.clone();
                        Rc::new(move |direction, window, cx| {
                            let next = (ix as isize + direction).rem_euclid(steps) as usize;
                            state.update(cx, |state, _| state.active = next);
                            window.focus(&triggers[next], cx);
                        })
                    })
                    .side(Side::Bottom)
                    .align(Align::Start)
                    .when_some(menu.width, |this, width| this.width(width))
                    .trigger(trigger)
                    .when_some(on_open_change.clone(), |this, handler| {
                        let step = handler.clone();
                        this.on_open_change(move |next, window, cx| handler(&next.then_some(ix), window, cx))
                            // Left and Right past a menu's edge open its neighbor, wrapping around.
                            .on_step(Rc::new(move |direction, window, cx| {
                                let next = (ix as isize + direction).rem_euclid(steps) as usize;
                                step(&Some(next), window, cx);
                            }))
                    })
                    .entries(menu.entries)
            })
            .collect();

        // `h-8 gap-0.5 rounded-lg border p-[3px]`, with no fill or shadow.
        div()
            .id(self.id)
            .flex()
            .items_center()
            .gap(px(2.0))
            .h(px(32.0))
            .p(px(3.0))
            .when_some(self.width, |this, width| this.w(width))
            .rounded(radius)
            .border_1()
            .border_color(border)
            .children(menus)
    }
}
