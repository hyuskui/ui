use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    sync::Arc,
    time::Duration,
};

use gpui::{
    canvas, div, prelude::*, px, relative, svg, Animation, AnimationExt, AnyElement, App, Bounds,
    ClickEvent, ElementId, FontWeight, Hsla, Pixels, Point, SharedString, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::popover::{animation_clock, ease, Align, Popover, Side, Transition, SLIDE_IN};

type SelectHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type OpenChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

const CHECK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>"#;
const CHEVRON_RIGHT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>"#;
/// The menu panel's border plus padding: a submenu opens this far right of its row so it
/// lines up with the outside of the parent panel.
const SUBMENU_GAP: Pixels = px(5.0);

#[derive(Clone, Copy, PartialEq)]
enum Indicator {
    Check(bool),
    Radio(bool),
}

/// One clickable row. Selecting it runs `on_select` and closes the menu.
pub struct MenuItem {
    label: SharedString,
    shortcut: Option<SharedString>,
    icon: Option<AnyElement>,
    indicator: Option<Indicator>,
    close_on_select: Option<bool>,
    disabled: bool,
    destructive: bool,
    on_select: Option<SelectHandler>,
}

impl MenuItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            shortcut: None,
            icon: None,
            indicator: None,
            close_on_select: None,
            disabled: false,
            destructive: false,
            on_select: None,
        }
    }

    /// Right-aligned hint such as "Ctrl+S". Display only: bind the keys in your app.
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// An icon before the label. Size it to 16px and give it a color: GPUI doesn't pass the
    /// text color down to SVGs.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Makes this a checkbox item that shows a check mark while `checked`. Flip your value
    /// in `on_select`. The menu stays open so several options can be toggled.
    pub fn checked(mut self, checked: bool) -> Self {
        self.indicator = Some(Indicator::Check(checked));
        self
    }

    /// Makes this a radio item that shows a dot while `selected`. Give each option in a group
    /// its own item and set your value in `on_select`. The menu stays open, as with
    /// checkbox items.
    pub fn radio(mut self, selected: bool) -> Self {
        self.indicator = Some(Indicator::Radio(selected));
        self
    }

    /// Whether selecting the item closes the menu. Defaults to `true`, or `false` for
    /// `checked` and `radio` items.
    pub fn close_on_select(mut self, close: bool) -> Self {
        self.close_on_select = Some(close);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Red text, for actions like "Delete".
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    pub fn on_select(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

/// A row that opens a nested menu to its right on hover. Build its rows the same way as the
/// menu's own.
pub struct Submenu {
    label: SharedString,
    icon: Option<AnyElement>,
    entries: Vec<MenuEntry>,
}

impl Submenu {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            entries: Vec::new(),
        }
    }

    /// An icon before the label, as with [`MenuItem::icon`].
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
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

    /// A further nested menu.
    pub fn submenu(mut self, submenu: Submenu) -> Self {
        self.entries.push(MenuEntry::Submenu(submenu));
        self
    }
}

/// The rows of a menu. Context menu renders the same list.
pub enum MenuEntry {
    Item(MenuItem),
    Label(SharedString),
    Separator,
    Submenu(Submenu),
}

/// Which submenu of one menu level is open, and where its panel was painted. A submenu
/// panel hangs outside its menu's bounds, so the menu checks [`SubmenuTracker::contains`]
/// before treating a click as outside. Keep one per open menu across frames.
#[derive(Default)]
pub struct SubmenuTracker {
    open: Cell<Option<usize>>,
    area: Cell<Option<Bounds<Pixels>>>,
    children: RefCell<HashMap<usize, Rc<SubmenuTracker>>>,
    /// The submenu that just closed and when, so it can animate out.
    closing: Cell<Option<(usize, Duration)>>,
    /// Whether the menu this tracker belongs to was open last frame.
    menu_open: Cell<bool>,
}

impl SubmenuTracker {
    /// Whether `position` is over an open submenu panel at any depth.
    pub fn contains(&self, position: Point<Pixels>) -> bool {
        let Some(open) = self.open.get() else {
            return false;
        };
        self.area.get().is_some_and(|area| area.contains(&position))
            || self.children.borrow().get(&open).is_some_and(|child| child.contains(position))
    }

    /// Closes every submenu, e.g. when the menu itself closes.
    pub fn reset(&self) {
        self.open.set(None);
        self.area.set(None);
        self.closing.set(None);
        self.children.borrow_mut().clear();
    }

    /// Closes every submenu when the menu opens again, so one left open when it closed fades
    /// out with the menu instead of vanishing first.
    pub fn track_menu_open(&self, open: bool) {
        if open && !self.menu_open.get() {
            self.reset();
        }
        self.menu_open.set(open);
    }

    /// Returns whether anything changed, so callers only redraw when needed.
    fn set_open(&self, open: Option<usize>, cx: &App) -> bool {
        if self.open.get() == open {
            return false;
        }
        if let Some(previous) = self.open.get() {
            if let Some(child) = self.children.borrow().get(&previous) {
                child.reset();
            }
            if !cx.reduce_motion() {
                self.closing.set(Some((previous, animation_clock(cx))));
            }
        }
        self.open.set(open);
        self.area.set(None);
        true
    }

    fn child(&self, ix: usize) -> Rc<SubmenuTracker> {
        self.children.borrow_mut().entry(ix).or_default().clone()
    }
}

#[derive(Clone, Copy)]
struct MenuColors {
    foreground: Hsla,
    background: Hsla,
    accent: Hsla,
    accent_fg: Hsla,
    muted_fg: Hsla,
    border: Hsla,
    destructive: Hsla,
}

/// Renders `entries` as a padded column. `close` runs after an item's own handler.
/// Submenus open on hover only when the list is redrawn with the same tracker, so prefer
/// [`DropdownMenu`] or the context menu, which keep one; see [`menu_list_with_submenus`].
pub fn menu_list(entries: Vec<MenuEntry>, close: Option<OpenChangeHandler>, cx: &App) -> impl IntoElement {
    menu_list_with_submenus(entries, close, Rc::default(), cx)
}

/// [`menu_list`] with a [`SubmenuTracker`] that the caller keeps across frames.
pub fn menu_list_with_submenus(
    entries: Vec<MenuEntry>,
    close: Option<OpenChangeHandler>,
    submenus: Rc<SubmenuTracker>,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let colors = MenuColors {
        foreground: theme.foreground,
        background: theme.background,
        accent: theme.accent,
        accent_fg: theme.accent_foreground,
        muted_fg: theme.muted_foreground,
        border: theme.border,
        destructive: theme.destructive,
    };
    let radius = theme.radius;
    entry_list(entries, close, submenus, colors, radius, animation_clock(cx))
}

fn entry_list(
    entries: Vec<MenuEntry>,
    close: Option<OpenChangeHandler>,
    submenus: Rc<SubmenuTracker>,
    colors: MenuColors,
    panel_radius: Pixels,
    now: Duration,
) -> gpui::Div {
    let radius = px(4.0);
    // Hovering any other row closes the open submenu.
    let hover_closes = |tracker: Rc<SubmenuTracker>| {
        move |hovered: &bool, window: &mut Window, cx: &mut App| {
            if *hovered && tracker.set_open(None, cx) {
                window.refresh();
            }
        }
    };

    div()
        .flex()
        .flex_col()
        .p_1()
        .children(entries.into_iter().enumerate().map(|(ix, entry)| match entry {
            MenuEntry::Label(label) => div()
                .px_2()
                .py(px(6.0))
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .child(label)
                .into_any_element(),
            MenuEntry::Separator => div()
                .mx(px(-4.0))
                .my_1()
                .h(px(1.0))
                .bg(colors.border)
                .into_any_element(),
            MenuEntry::Item(item) => {
                let disabled = item.disabled;
                let close_on_select = item.close_on_select.unwrap_or(item.indicator.is_none());
                let close = close.clone().filter(|_| close_on_select);
                let destructive = colors.destructive;
                let indicator = item.indicator.map(|indicator| {
                    let slot = div().flex().flex_none().items_center().justify_center().size(px(16.0));
                    match indicator {
                        Indicator::Check(checked) => slot.when(checked, |this| {
                            this.child(svg().data(CHECK).size(px(16.0)).text_color(colors.foreground))
                        }),
                        Indicator::Radio(selected) => slot.when(selected, |this| {
                            this.child(div().size(px(8.0)).rounded_full().bg(colors.foreground))
                        }),
                    }
                });
                div()
                    .id(("menu-item", ix))
                    .flex()
                    .items_center()
                    .gap_2()
                    .h(px(32.0))
                    .px_2()
                    .rounded(radius)
                    .text_sm()
                    .on_hover(hover_closes(submenus.clone()))
                    .when(item.destructive, |this| this.text_color(destructive))
                    .when(disabled, |this| this.opacity(0.5).cursor_not_allowed())
                    .when(!disabled, |this| {
                        let destructive_item = item.destructive;
                        this.cursor_pointer().hover(move |style| {
                            let style = style.bg(if destructive_item {
                                destructive.opacity(0.1)
                            } else {
                                colors.accent
                            });
                            if destructive_item { style } else { style.text_color(colors.accent_fg) }
                        })
                    })
                    .when(!disabled, |this| {
                        let on_select = item.on_select.clone();
                        this.on_click(move |event, window, cx| {
                            if let Some(on_select) = &on_select {
                                on_select(event, window, cx);
                            }
                            if let Some(close) = &close {
                                close(&false, window, cx);
                            }
                        })
                    })
                    .children(item.icon)
                    .child(div().flex_1().child(item.label))
                    .when_some(item.shortcut, |this, shortcut| {
                        this.child(div().text_xs().text_color(colors.muted_fg).child(shortcut))
                    })
                    .children(indicator)
                    .into_any_element()
            }
            MenuEntry::Submenu(submenu) => {
                let open = submenus.open.get() == Some(ix);
                // How far a submenu that just closed is through its exit, if it still is.
                let exit = Transition::POPOVER.exit;
                let closing = submenus
                    .closing
                    .get()
                    .filter(|(closed, _)| *closed == ix && !open)
                    .map(|(_, since)| now.saturating_sub(since).as_secs_f32() / exit.as_secs_f32())
                    .filter(|progress| *progress < 1.0);
                let panel = (open || closing.is_some()).then(|| {
                    let area = submenus.clone();
                    let body = div()
                        .when(open, |this| this.occlude())
                        .min_w(px(192.0))
                        .rounded(panel_radius)
                        .border_1()
                        .border_color(colors.border)
                        .bg(colors.background)
                        .text_color(colors.foreground)
                        .shadow_md()
                        .child(entry_list(
                            submenu.entries,
                            close.clone(),
                            submenus.child(ix),
                            colors,
                            panel_radius,
                            now,
                        ));
                    let body = match closing {
                        // fade-out-0 zoom-out-95: fades while drifting back toward its row.
                        Some(progress) => {
                            let t = ease(progress);
                            body.opacity(1.0 - t)
                                .left(-px(4.0) * t)
                                // `entry_list` has no window, so the panel asks for its own
                                // frames until the exit is over.
                                .child(
                                    canvas(|_, window, _| window.request_animation_frame(), |_, _, _, _| {})
                                        .absolute()
                                        .size_0(),
                                )
                                .into_any_element()
                        }
                        // fade-in-0 zoom-in-95 slide-in-from-left-2, replayed on each mount.
                        None => body
                            .with_animation(
                                ("submenu-in", ix),
                                Animation::new(Transition::POPOVER.enter).with_easing(ease),
                                |body, t| body.opacity(t).left(-SLIDE_IN * (1.0 - t)),
                            )
                            .into_any_element(),
                    };
                    div()
                        .absolute()
                        .top(-SUBMENU_GAP)
                        .left(relative(1.0))
                        .ml(SUBMENU_GAP)
                        .when(open, |this| {
                            this.on_children_prepainted(move |bounds, _, _| {
                                area.area.set(bounds.first().copied());
                            })
                        })
                        .child(body)
                });
                let hover = submenus.clone();
                let click = submenus.clone();
                div()
                    .id(("menu-submenu", ix))
                    .relative()
                    .flex()
                    .items_center()
                    .gap_2()
                    .h(px(32.0))
                    .px_2()
                    .rounded(radius)
                    .text_sm()
                    .cursor_pointer()
                    .when(open, |this| this.bg(colors.accent).text_color(colors.accent_fg))
                    .hover(move |style| style.bg(colors.accent).text_color(colors.accent_fg))
                    .on_hover(move |hovered, window, cx| {
                        if *hovered && hover.set_open(Some(ix), cx) {
                            window.refresh();
                        }
                    })
                    // A click opens it too, for pointers that can't hover.
                    .on_click(move |_, window, cx| {
                        if click.set_open(Some(ix), cx) {
                            window.refresh();
                        }
                    })
                    .children(submenu.icon)
                    .child(div().flex_1().child(submenu.label))
                    .child(svg().data(CHEVRON_RIGHT).size(px(16.0)).text_color(colors.muted_fg))
                    .children(panel)
                    .into_any_element()
            }
        }))
}

/// A menu that opens from a trigger. The parent view owns `open`.
#[derive(IntoElement)]
pub struct DropdownMenu {
    id: ElementId,
    open: bool,
    trigger: Option<AnyElement>,
    entries: Vec<MenuEntry>,
    align: Align,
    width: gpui::Pixels,
    full_width: bool,
    side: Side,
    on_open_change: Option<OpenChangeHandler>,
}

impl DropdownMenu {
    pub fn new(id: impl Into<ElementId>, open: bool) -> Self {
        Self {
            id: id.into(),
            open,
            trigger: None,
            entries: Vec::new(),
            align: Align::Start,
            width: px(224.0),
            full_width: false,
            side: Side::Bottom,
            on_open_change: None,
        }
    }

    /// The element that toggles the menu when clicked.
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

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Which side of the trigger the menu opens on. Below it by default.
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// Stretches the trigger to the menu's full width, such as a switcher filling a sidebar row.
    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    pub fn width(mut self, width: impl Into<gpui::Pixels>) -> Self {
        self.width = width.into();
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

impl RenderOnce for DropdownMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let submenus = window
            .use_keyed_state(
                ElementId::NamedChild(Arc::new(self.id.clone()), "submenus".into()),
                cx,
                |_, _| Rc::new(SubmenuTracker::default()),
            )
            .read(cx)
            .clone();
        submenus.track_menu_open(self.open);

        let on_open_change = self.on_open_change;
        let list = menu_list_with_submenus(self.entries, on_open_change.clone(), submenus.clone(), cx);

        Popover::new(self.id, self.open)
            .side(self.side)
            .align(self.align)
            .width(self.width)
            .padded(false)
            .full_width(self.full_width)
            .when_some(self.trigger, |this, trigger| this.trigger(trigger))
            .when_some(on_open_change, |this, handler| {
                this.on_open_change(move |open, window, cx| {
                    // The popover sees a click in a submenu as outside its panel. Escape still
                    // closes, since only a pointer press is over the submenu.
                    let in_submenu = !window.last_input_was_keyboard()
                        && submenus.contains(window.mouse_position());
                    if *open || !in_submenu {
                        handler(open, window, cx);
                    }
                })
            })
            .child(list)
    }
}
