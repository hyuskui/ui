use gpui::{
    div, Action, App, ElementId, Global, KeyBinding, Menu, MenuItem as OsMenuItem, OperatingSystem, OsAction,
    PlatformTarget, SharedString, SystemMenuType, Window, prelude::*,
};

use crate::ui::dropdown_menu::{MenuItem, Submenu};
use crate::ui::menubar::{Menubar, MenubarMenu};

/// One row of an [`AppMenu`]: a label, the action it dispatches and, optionally, its shortcut.
pub struct AppMenuItem {
    label: SharedString,
    action: Box<dyn Action>,
    keys: Option<SharedString>,
    os_action: Option<OsAction>,
    checked: bool,
    disabled: bool,
}

impl AppMenuItem {
    pub fn new(label: impl Into<SharedString>, action: impl Action) -> Self {
        Self {
            label: label.into(),
            action: Box::new(action),
            keys: None,
            os_action: None,
            checked: false,
            disabled: false,
        }
    }

    /// The shortcut, such as `"secondary-z"` or `"cmd-shift-z"`. [`set_app_menus`] binds it, so
    /// the key works and the menu shows it. `secondary` is ⌘ on macOS and Ctrl elsewhere.
    /// macOS can only show a single keystroke, not a sequence like `"cmd-k cmd-s"`.
    pub fn keys(mut self, keys: impl Into<SharedString>) -> Self {
        self.keys = Some(keys.into());
        self
    }

    /// Ties the item to a standard macOS command (Cut, Copy, Paste, Select All, Undo, Redo), so
    /// the system treats it as the real Edit command.
    pub fn os_action(mut self, os_action: OsAction) -> Self {
        self.os_action = Some(os_action);
        self
    }

    /// Shows a check mark. Rebuild and set the menus when your value changes.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Clone for AppMenuItem {
    fn clone(&self) -> Self {
        Self {
            label: self.label.clone(),
            action: self.action.boxed_clone(),
            keys: self.keys.clone(),
            os_action: self.os_action,
            checked: self.checked,
            disabled: self.disabled,
        }
    }
}

#[derive(Clone)]
enum AppMenuEntry {
    Item(AppMenuItem),
    Separator,
    Submenu(AppMenu),
    Services,
}

/// One top-level menu, such as File or Edit, or a submenu inside one.
#[derive(Clone)]
pub struct AppMenu {
    name: SharedString,
    entries: Vec<AppMenuEntry>,
    disabled: bool,
}

impl AppMenu {
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self { name: name.into(), entries: Vec::new(), disabled: false }
    }

    pub fn item(mut self, item: AppMenuItem) -> Self {
        self.entries.push(AppMenuEntry::Item(item));
        self
    }

    pub fn separator(mut self) -> Self {
        self.entries.push(AppMenuEntry::Separator);
        self
    }

    /// A row that opens a nested menu.
    pub fn submenu(mut self, submenu: AppMenu) -> Self {
        self.entries.push(AppMenuEntry::Submenu(submenu));
        self
    }

    /// The macOS Services submenu, filled in by the system. Put it in the first menu (the app
    /// menu). Other platforms leave it out.
    pub fn services(mut self) -> Self {
        self.entries.push(AppMenuEntry::Services);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn bindings(&self, cx: &App, out: &mut Vec<KeyBinding>) {
        for entry in &self.entries {
            match entry {
                AppMenuEntry::Item(AppMenuItem { keys: Some(keys), action, .. }) => {
                    // No context, so the binding applies everywhere and macOS shows it.
                    match KeyBinding::load(keys, action.boxed_clone(), None, false, None, cx) {
                        Ok(binding) => out.push(binding),
                        Err(err) => log_invalid(keys, &err.to_string()),
                    }
                }
                AppMenuEntry::Submenu(menu) => menu.bindings(cx, out),
                _ => {}
            }
        }
    }

    fn os_menu(&self) -> Menu {
        Menu::new(self.name.clone())
            .disabled(self.disabled)
            .items(self.entries.iter().map(|entry| match entry {
                AppMenuEntry::Item(item) => OsMenuItem::Action {
                    name: item.label.clone(),
                    action: item.action.boxed_clone(),
                    os_action: item.os_action,
                    checked: item.checked,
                    disabled: item.disabled,
                },
                AppMenuEntry::Separator => OsMenuItem::separator(),
                AppMenuEntry::Submenu(menu) => OsMenuItem::submenu(menu.os_menu()),
                AppMenuEntry::Services => OsMenuItem::os_submenu("Services", SystemMenuType::Services),
            }))
    }
}

fn log_invalid(keys: &str, err: &str) {
    eprintln!("app_menu: invalid shortcut {keys:?}: {err}");
}

struct AppMenus(Vec<AppMenu>);

impl Global for AppMenus {}

/// Installs the app's menus. Call it at startup, and again whenever an item's label, check
/// mark or enabled state changes.
///
/// - Binds every item's [`keys`](AppMenuItem::keys).
/// - On macOS, makes them the menu bar at the top of the screen. The first menu is the app
///   menu, titled with your app's name whatever you call it.
/// - Keeps them for [`AppMenubar`], which draws them inside a window on Windows, Linux and the
///   web, where there is no system menu bar.
///
/// An item is greyed out unless something handles its action: register app-wide actions such
/// as Quit with `cx.on_action`, and per-window ones with `.on_action` on your root view.
pub fn set_app_menus(menus: Vec<AppMenu>, cx: &mut App) {
    let mut bindings = Vec::new();
    for menu in &menus {
        menu.bindings(cx, &mut bindings);
    }
    cx.bind_keys(bindings);
    cx.set_menus(menus.iter().map(AppMenu::os_menu));
    cx.set_global(AppMenus(menus));
}

/// The menus from [`set_app_menus`], drawn inside the window as a [`Menubar`]. Put it in your
/// title bar. On a native macOS app it draws nothing, since the menus are already in the
/// system menu bar; call [`always`](Self::always) to draw it anyway.
#[derive(IntoElement)]
pub struct AppMenubar {
    id: ElementId,
    always: bool,
}

impl AppMenubar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), always: false }
    }

    /// Draws the bar on macOS too.
    pub fn always(mut self, always: bool) -> Self {
        self.always = always;
        self
    }
}

impl RenderOnce for AppMenubar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let platform = cx.platform_info();
        let native_mac = platform.os == OperatingSystem::Mac && platform.target == PlatformTarget::Native;
        let menus = cx.try_global::<AppMenus>().map(|menus| menus.0.clone()).unwrap_or_default();
        if (native_mac && !self.always) || menus.is_empty() {
            return div().into_any_element();
        }

        let open_state = window.use_keyed_state(self.id.clone(), cx, |_, _| None::<usize>);
        let open = *open_state.read(cx);
        let mac = platform.os == OperatingSystem::Mac;

        let mut bar = Menubar::new(self.id, open).on_open_change(move |next, _, cx| {
            open_state.update(cx, |open, cx| {
                *open = *next;
                cx.notify();
            });
        });
        for (ix, menu) in menus.into_iter().enumerate() {
            // Only the open menu's rows are shown, so only they need checking. A closed bar
            // skips the check, which also keeps it off the first frame, before there is a
            // rendered tree to check against.
            let check = open == Some(ix);
            let mut top = MenubarMenu::new(menu.name.clone());
            for entry in menu.entries {
                top = match entry {
                    AppMenuEntry::Item(item) => top.item(row(item, mac, check, window, cx)),
                    AppMenuEntry::Separator => top.separator(),
                    AppMenuEntry::Submenu(sub) => top.submenu(submenu(sub, mac, check, window, cx)),
                    AppMenuEntry::Services => top,
                };
            }
            bar = bar.menu(top);
        }
        bar.into_any_element()
    }
}

fn submenu(menu: AppMenu, mac: bool, check: bool, window: &Window, cx: &mut App) -> Submenu {
    let mut sub = Submenu::new(menu.name);
    for entry in menu.entries {
        sub = match entry {
            AppMenuEntry::Item(item) => sub.item(row(item, mac, check, window, cx)),
            AppMenuEntry::Separator => sub.separator(),
            AppMenuEntry::Submenu(inner) => sub.submenu(submenu(inner, mac, check, window, cx)),
            AppMenuEntry::Services => sub,
        };
    }
    sub
}

fn row(item: AppMenuItem, mac: bool, check: bool, window: &Window, cx: &mut App) -> MenuItem {
    // As macOS does, grey out items nothing would handle: no handler on the focused path in
    // this window, and no app-wide `cx.on_action`.
    let available = !check
        || window.is_action_available(item.action.as_ref(), cx)
        || cx.is_action_available(item.action.as_ref());
    // The latest binding wins, as in GPUI's keymap. Like macOS, show only single keystrokes.
    let shortcut = cx
        .key_bindings()
        .borrow()
        .bindings_for_action(item.action.as_ref())
        .last()
        .filter(|binding| binding.keystrokes().len() == 1)
        .map(|binding| {
            let keystroke = &binding.keystrokes()[0];
            shortcut_text(keystroke.modifiers(), keystroke.key(), mac)
        });
    let action = item.action;
    let mut menu_item = MenuItem::new(item.label).disabled(item.disabled || !available);
    if item.checked {
        menu_item = menu_item.checked(true).close_on_select(true);
    }
    if let Some(shortcut) = shortcut {
        menu_item = menu_item.shortcut(shortcut);
    }
    menu_item
        .on_select(move |_, window, cx| {
            // After the menu closes and hands focus back, so the action reaches the focused view.
            let action = action.boxed_clone();
            window.defer(cx, move |window, cx| window.dispatch_action(action, cx));
        })
}

/// macOS order and symbols (⌃⌥⇧⌘Z), or `Ctrl+Shift+Z` elsewhere.
fn shortcut_text(modifiers: &gpui::Modifiers, key: &str, mac: bool) -> SharedString {
    let key = match key {
        "enter" => if mac { "↩" } else { "Enter" }.to_string(),
        "backspace" => if mac { "⌫" } else { "Backspace" }.to_string(),
        "delete" => if mac { "⌦" } else { "Delete" }.to_string(),
        "escape" => if mac { "⎋" } else { "Esc" }.to_string(),
        "tab" => if mac { "⇥" } else { "Tab" }.to_string(),
        "space" => "Space".to_string(),
        "up" => "↑".to_string(),
        "down" => "↓".to_string(),
        "left" => "←".to_string(),
        "right" => "→".to_string(),
        key => {
            let mut chars = key.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect(),
                None => String::new(),
            }
        }
    };
    if mac {
        let mut text = String::new();
        for (on, symbol) in [
            (modifiers.control, '⌃'),
            (modifiers.alt, '⌥'),
            (modifiers.shift, '⇧'),
            (modifiers.platform, '⌘'),
        ] {
            if on {
                text.push(symbol);
            }
        }
        text.push_str(&key);
        text.into()
    } else {
        let mut parts = Vec::new();
        for (on, name) in [
            (modifiers.control, "Ctrl"),
            (modifiers.platform, "Super"),
            (modifiers.alt, "Alt"),
            (modifiers.shift, "Shift"),
        ] {
            if on {
                parts.push(name.to_string());
            }
        }
        parts.push(key);
        parts.join("+").into()
    }
}
