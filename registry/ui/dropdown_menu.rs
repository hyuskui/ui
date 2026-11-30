use std::rc::Rc;

use gpui::{div, prelude::*, px, AnyElement, App, ClickEvent, ElementId, FontWeight, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::popover::{Align, Popover, Side};

type SelectHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type OpenChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// One clickable row. Selecting it runs `on_select` and closes the menu.
pub struct MenuItem {
    label: SharedString,
    shortcut: Option<SharedString>,
    disabled: bool,
    destructive: bool,
    on_select: Option<SelectHandler>,
}

impl MenuItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            shortcut: None,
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

/// The rows of a menu. Context menu renders the same list.
pub enum MenuEntry {
    Item(MenuItem),
    Label(SharedString),
    Separator,
}

/// Renders `entries` as a padded column. `close` runs after an item's own handler.
pub fn menu_list(entries: Vec<MenuEntry>, close: Option<OpenChangeHandler>, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    let (accent, accent_fg, muted_fg, border, destructive) = (
        theme.accent,
        theme.accent_foreground,
        theme.muted_foreground,
        theme.border,
        theme.destructive,
    );
    let radius = px(4.0);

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
                .bg(border)
                .into_any_element(),
            MenuEntry::Item(item) => {
                let disabled = item.disabled;
                let close = close.clone();
                div()
                    .id(("menu-item", ix))
                    .flex()
                    .items_center()
                    .gap_2()
                    .h(px(32.0))
                    .px_2()
                    .rounded(radius)
                    .text_sm()
                    .when(item.destructive, |this| this.text_color(destructive))
                    .when(disabled, |this| this.opacity(0.5).cursor_not_allowed())
                    .when(!disabled, |this| {
                        let destructive_item = item.destructive;
                        this.cursor_pointer().hover(move |style| {
                            let style = style.bg(if destructive_item {
                                destructive.opacity(0.1)
                            } else {
                                accent
                            });
                            if destructive_item { style } else { style.text_color(accent_fg) }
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
                    .child(div().flex_1().child(item.label))
                    .when_some(item.shortcut, |this, shortcut| {
                        this.child(div().text_xs().text_color(muted_fg).child(shortcut))
                    })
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

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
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
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let on_open_change = self.on_open_change;
        let list = menu_list(self.entries, on_open_change.clone(), cx);

        Popover::new(self.id, self.open)
            .side(Side::Bottom)
            .align(self.align)
            .width(self.width)
            .padded(false)
            .when_some(self.trigger, |this, trigger| this.trigger(trigger))
            .when_some(on_open_change, |this, handler| {
                this.on_open_change(move |open, window, cx| handler(open, window, cx))
            })
            .child(list)
    }
}
