use gpui::{actions, div, prelude::*, px, Context, FocusHandle, OsAction, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::app_menu::{set_app_menus, AppMenu, AppMenuItem, AppMenubar};

actions!(
    app_menu_demo,
    [About, Quit, NewFile, Open, Save, Undo, Redo, Cut, Copy, Paste, SelectAll, ToggleSidebar]
);

/// Call once at startup, and again when a label or check mark changes. On macOS these become
/// the menu bar at the top of the screen.
pub fn app_menus(sidebar: bool) -> Vec<AppMenu> {
    vec![
        // The first menu is the app menu. macOS titles it with the app's name.
        AppMenu::new("Acme")
            .item(AppMenuItem::new("About Acme", About))
            .separator()
            .services()
            .separator()
            .item(AppMenuItem::new("Quit Acme", Quit).keys("secondary-q")),
        AppMenu::new("File")
            .item(AppMenuItem::new("New File", NewFile).keys("secondary-n"))
            .item(AppMenuItem::new("Open...", Open).keys("secondary-o"))
            .separator()
            .item(AppMenuItem::new("Save", Save).keys("secondary-s")),
        // A menu titled "Edit" also gets the items macOS adds itself, such as Emoji & Symbols.
        AppMenu::new("Edit")
            .item(AppMenuItem::new("Undo", Undo).keys("secondary-z").os_action(OsAction::Undo))
            .item(AppMenuItem::new("Redo", Redo).keys("secondary-shift-z").os_action(OsAction::Redo))
            .separator()
            .item(AppMenuItem::new("Cut", Cut).keys("secondary-x").os_action(OsAction::Cut))
            .item(AppMenuItem::new("Copy", Copy).keys("secondary-c").os_action(OsAction::Copy))
            .item(AppMenuItem::new("Paste", Paste).keys("secondary-v").os_action(OsAction::Paste))
            .item(AppMenuItem::new("Select All", SelectAll).keys("secondary-a").os_action(OsAction::SelectAll)),
        AppMenu::new("View").item(AppMenuItem::new("Show Sidebar", ToggleSidebar).keys("secondary-b").checked(sidebar)),
    ]
}

#[derive(Default)]
pub struct AppMenuDemo {
    focus: Option<FocusHandle>,
    sidebar: bool,
    last: Option<SharedString>,
}

impl AppMenuDemo {
    fn ran(&mut self, name: &'static str, cx: &mut Context<Self>) {
        self.last = Some(name.into());
        cx.notify();
    }
}

impl Render for AppMenuDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focus = match &self.focus {
            Some(focus) => focus.clone(),
            None => {
                // First frame: install the menus and focus the view, so its handlers enable the items.
                set_app_menus(app_menus(self.sidebar), cx);
                let focus = cx.focus_handle();
                window.focus(&focus, cx);
                self.focus = Some(focus.clone());
                focus
            }
        };
        let theme = cx.theme();
        let status: SharedString = match &self.last {
            Some(name) => format!("Ran {name}").into(),
            None => "Pick an item or press its shortcut".into(),
        };

        div()
            .track_focus(&focus)
            .flex()
            .flex_col()
            .gap(px(16.0))
            // A real app calls `cx.quit()` here, and registers app-wide actions with `cx.on_action`.
            .on_action(cx.listener(|this, _: &Quit, _, cx| this.ran("Quit", cx)))
            .on_action(cx.listener(|this, _: &About, _, cx| this.ran("About", cx)))
            .on_action(cx.listener(|this, _: &NewFile, _, cx| this.ran("New File", cx)))
            .on_action(cx.listener(|this, _: &Open, _, cx| this.ran("Open", cx)))
            .on_action(cx.listener(|this, _: &Save, _, cx| this.ran("Save", cx)))
            .on_action(cx.listener(|this, _: &Undo, _, cx| this.ran("Undo", cx)))
            .on_action(cx.listener(|this, _: &Redo, _, cx| this.ran("Redo", cx)))
            .on_action(cx.listener(|this, _: &Cut, _, cx| this.ran("Cut", cx)))
            .on_action(cx.listener(|this, _: &Copy, _, cx| this.ran("Copy", cx)))
            .on_action(cx.listener(|this, _: &Paste, _, cx| this.ran("Paste", cx)))
            .on_action(cx.listener(|this, _: &SelectAll, _, cx| this.ran("Select All", cx)))
            .on_action(cx.listener(|this, _: &ToggleSidebar, _, cx| {
                this.sidebar = !this.sidebar;
                // Rebuild the menus so the check mark follows.
                set_app_menus(app_menus(this.sidebar), cx);
                this.ran("Show Sidebar", cx);
            }))
            // `always` draws the bar on macOS too; in an app, leave it to the system menu bar there.
            .child(AppMenubar::new("app-menubar").always(true))
            .child(div().text_sm().text_color(theme.muted_foreground).child(status))
    }
}

