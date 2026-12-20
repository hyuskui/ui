//! Light, dark or the system's appearance for the whole app, like `next-themes` for shadcn/ui.
//!
//! ```ignore
//! // At startup, after `theme::init`. Read the saved mode back here if you keep one.
//! ThemeProvider::new(ThemeMode::System)
//!     .on_change(|mode, _cx| save_setting("theme", mode.key()))
//!     .install(cx);
//!
//! // In every window you open, so System follows the OS while the app runs:
//! cx.open_window(options, |window, cx| {
//!     follow_system_appearance(window, cx);
//!     cx.new(|cx| Root::new(cx))
//! });
//!
//! // Anywhere:
//! set_theme_mode(ThemeMode::Dark, cx);
//! ```
//!
//! [`ModeToggle`] is shadcn's mode toggle: a button that opens Light, Dark and System.

use std::rc::Rc;
use std::sync::Arc;

use gpui::{px, App, ElementId, Global, IntoElement, ParentElement, RenderOnce, Styled, Window, WindowAppearance};

use crate::icons::{icon, MONITOR, MOON, SUN};
use crate::theme::{ActiveTheme, Theme};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};
use crate::ui::popover::Align;

/// Which theme the app shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ThemeMode {
    Light,
    Dark,
    /// Light or dark as the OS is set, and changes when it does. In the browser this is
    /// `prefers-color-scheme`.
    #[default]
    System,
}

impl ThemeMode {
    pub const ALL: [ThemeMode; 3] = [ThemeMode::Light, ThemeMode::Dark, ThemeMode::System];

    /// "Light", "Dark" or "System", for menus.
    pub fn label(self) -> &'static str {
        match self {
            ThemeMode::Light => "Light",
            ThemeMode::Dark => "Dark",
            ThemeMode::System => "System",
        }
    }

    /// "light", "dark" or "system", the values `next-themes` stores, for saving the choice.
    pub fn key(self) -> &'static str {
        match self {
            ThemeMode::Light => "light",
            ThemeMode::Dark => "dark",
            ThemeMode::System => "system",
        }
    }

    /// Reads back what [`ThemeMode::key`] wrote.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.key() == key)
    }
}

type ThemeFn = Rc<dyn Fn() -> Theme>;
type ChangeHandler = Rc<dyn Fn(ThemeMode, &mut App)>;

/// Holds the mode and the two themes it picks between. Build it, then [`ThemeProvider::install`].
pub struct ThemeProvider {
    mode: ThemeMode,
    light: ThemeFn,
    dark: ThemeFn,
    on_change: Option<ChangeHandler>,
}

impl Global for ThemeProvider {}

impl ThemeProvider {
    /// Starts in `mode` with [`Theme::light`] and [`Theme::dark`].
    pub fn new(mode: ThemeMode) -> Self {
        Self {
            mode,
            light: Rc::new(Theme::light),
            dark: Rc::new(Theme::dark),
            on_change: None,
        }
    }

    /// The theme for light mode, such as your own `Theme::ember`.
    pub fn light(mut self, theme: impl Fn() -> Theme + 'static) -> Self {
        self.light = Rc::new(theme);
        self
    }

    /// The theme for dark mode.
    pub fn dark(mut self, theme: impl Fn() -> Theme + 'static) -> Self {
        self.dark = Rc::new(theme);
        self
    }

    /// Runs after [`set_theme_mode`] picks a new mode, to save it. Not called when the OS
    /// appearance changes under System, since the choice is still System.
    pub fn on_change(mut self, handler: impl Fn(ThemeMode, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Makes this the app's provider and sets the [`Theme`] global for its mode. Call it again
    /// with other themes to restyle the running app.
    pub fn install(self, cx: &mut App) {
        cx.set_global(self);
        apply(None, cx);
    }
}

/// The chosen mode. Without a provider, Light or Dark from how dark the current theme is.
pub fn theme_mode(cx: &App) -> ThemeMode {
    match cx.try_global::<ThemeProvider>() {
        Some(provider) => provider.mode,
        None if cx.theme().background.l < 0.5 => ThemeMode::Dark,
        None => ThemeMode::Light,
    }
}

/// Whether the dark theme is showing: Dark, or System while the OS is dark. `resolvedTheme` in
/// `next-themes`.
pub fn is_dark(cx: &App) -> bool {
    match theme_mode(cx) {
        ThemeMode::Light => false,
        ThemeMode::Dark => true,
        ThemeMode::System => appearance_is_dark(cx.window_appearance()),
    }
}

/// Switches the whole app to `mode` and redraws every window. Installs a provider with the
/// built-in themes if there isn't one.
pub fn set_theme_mode(mode: ThemeMode, cx: &mut App) {
    if !cx.has_global::<ThemeProvider>() {
        cx.set_global(ThemeProvider::new(mode));
    }
    let changed = cx.global::<ThemeProvider>().mode != mode;
    cx.global_mut::<ThemeProvider>().mode = mode;
    apply(None, cx);
    let on_change = cx.global::<ThemeProvider>().on_change.clone().filter(|_| changed);
    if let Some(on_change) = on_change {
        on_change(mode, cx);
    }
}

/// Re-themes the app when the OS switches between light and dark while the mode is System.
/// Call it once for each window, when you open it.
pub fn follow_system_appearance(window: &mut Window, _cx: &mut App) {
    window
        .observe_window_appearance(|window, cx| {
            if theme_mode(cx) == ThemeMode::System {
                apply(Some(window.appearance()), cx);
            }
        })
        .detach();
}

fn appearance_is_dark(appearance: WindowAppearance) -> bool {
    matches!(appearance, WindowAppearance::Dark | WindowAppearance::VibrantDark)
}

/// Sets the [`Theme`] global for the provider's mode. `appearance` is the window's, when a
/// window reported a change; otherwise the app's.
fn apply(appearance: Option<WindowAppearance>, cx: &mut App) {
    let Some(provider) = cx.try_global::<ThemeProvider>() else {
        return;
    };
    let dark = match provider.mode {
        ThemeMode::Light => false,
        ThemeMode::Dark => true,
        ThemeMode::System => appearance_is_dark(appearance.unwrap_or_else(|| cx.window_appearance())),
    };
    let theme = if dark { (provider.dark)() } else { (provider.light)() };
    cx.set_global(theme);
    cx.refresh_windows();
}

/// shadcn's mode toggle: an outline icon button showing a sun in light mode and a moon in dark,
/// with a menu of Light, Dark and System.
#[derive(IntoElement)]
pub struct ModeToggle {
    id: ElementId,
    size: ButtonSize,
    align: Align,
    show_selection: bool,
}

impl ModeToggle {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            size: ButtonSize::Md,
            align: Align::End,
            show_selection: false,
        }
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Where the menu lines up with the button. Its right edges by default, for a header.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Marks the chosen mode in the menu and gives each row its icon, so System reads as
    /// chosen even though it looks the same as Light or Dark.
    pub fn show_selection(mut self, show: bool) -> Self {
        self.show_selection = show;
        self
    }
}

impl RenderOnce for ModeToggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let child = |name: &str| ElementId::NamedChild(Arc::new(self.id.clone()), name.into());
        let open = window.use_keyed_state(child("open"), cx, |_, _| false);
        let is_open = *open.read(cx);
        let mode = theme_mode(cx);
        let color = cx.theme().foreground;

        let trigger = Button::new(child("trigger"), "")
            .variant(ButtonVariant::Outline)
            .size(self.size)
            .icon_only()
            .expanded(is_open)
            .leading(icon(if is_dark(cx) { MOON } else { SUN }).text_color(color));

        let mut menu = DropdownMenu::new(self.id, is_open)
            .trigger(trigger)
            .align(self.align)
            .width(px(128.0))
            .on_open_change(move |next: &bool, _, cx| {
                open.update(cx, |open, cx| {
                    *open = *next;
                    cx.notify();
                })
            });
        for option in ThemeMode::ALL {
            let mut item = MenuItem::new(option.label()).on_select(move |_, _, cx| set_theme_mode(option, cx));
            if self.show_selection {
                let glyph = match option {
                    ThemeMode::Light => SUN,
                    ThemeMode::Dark => MOON,
                    ThemeMode::System => MONITOR,
                };
                item = item.icon_svg(glyph).radio(option == mode);
            }
            menu = menu.item(item);
        }
        gpui::div().child(menu)
    }
}
