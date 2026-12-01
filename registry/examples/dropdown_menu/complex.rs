//! Complex
//!
//! Labelled groups, icons, shortcuts, checkbox and radio items and nested submenus in one menu.
//! @order 11

use gpui::{div, prelude::*, px, ClickEvent, Context, Window};

use crate::icons::{
    BELL, CIRCLE_HELP, CREDIT_CARD, DOWNLOAD, ELLIPSIS, EYE, FILE, FILE_CODE, FILE_TEXT,
    FOLDER, FOLDER_OPEN, FOLDER_SEARCH, KEYBOARD, LANGUAGES, LAYOUT, LOG_OUT, MAIL, MONITOR, MOON,
    PALETTE, SAVE, SETTINGS, SHIELD, SUN, USER,
};
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem, Submenu};

const THEMES: [(&str, &[u8]); 3] = [("Light", SUN), ("Dark", MOON), ("System", MONITOR)];

pub struct DropdownMenuComplex {
    open: bool,
    email: bool,
    sms: bool,
    push: bool,
    theme: usize,
}

// Email and push notifications start on, so `Default` is written out instead of derived.
impl Default for DropdownMenuComplex {
    fn default() -> Self {
        Self {
            open: false,
            email: true,
            sms: false,
            push: true,
            theme: 0,
        }
    }
}

impl Render for DropdownMenuComplex {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {

        let mut appearance = Submenu::new("Theme").icon_svg(PALETTE).label("Appearance");
        for (ix, (label, data)) in THEMES.into_iter().enumerate() {
            appearance = appearance.item(MenuItem::new(label).icon_svg(data).radio(self.theme == ix).on_select(
                cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.theme = ix;
                    cx.notify();
                }),
            ));
        }

        // Sized so the menu opens downward and its submenus fit beside it in the preview.
        div().h(px(600.0)).w(px(560.0)).child(
            DropdownMenu::new("dropdown-menu-complex", self.open)
                .trigger(Button::new("dropdown-menu-complex-trigger", "Complex Menu").variant(ButtonVariant::Outline).expanded(self.open))
                .width(px(176.0))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .label("File")
                .item(MenuItem::new("New File").icon_svg(FILE).shortcut("⌘N"))
                .item(MenuItem::new("New Folder").icon_svg(FOLDER).shortcut("⇧⌘N"))
                .submenu(
                    Submenu::new("Open Recent")
                        .icon_svg(FOLDER_OPEN)
                        .label("Recent Projects")
                        .item(MenuItem::new("Project Alpha").icon_svg(FILE_CODE))
                        .item(MenuItem::new("Project Beta").icon_svg(FILE_CODE))
                        .submenu(
                            Submenu::new("More Projects")
                                .icon_svg(ELLIPSIS)
                                .item(MenuItem::new("Project Gamma").icon_svg(FILE_CODE))
                                .item(MenuItem::new("Project Delta").icon_svg(FILE_CODE)),
                        )
                        .separator()
                        .item(MenuItem::new("Browse...").icon_svg(FOLDER_SEARCH)),
                )
                .separator()
                .item(MenuItem::new("Save").icon_svg(SAVE).shortcut("⌘S"))
                .item(MenuItem::new("Export").icon_svg(DOWNLOAD).shortcut("⇧⌘E"))
                .separator()
                .label("View")
                .item(toggle("Show Sidebar", EYE, self.email, cx, |this| &mut this.email))
                .item(toggle("Show Status Bar", LAYOUT, self.sms, cx, |this| &mut this.sms))
                .submenu(appearance)
                .separator()
                .label("Account")
                .item(MenuItem::new("Profile").icon_svg(USER).shortcut("⇧⌘P"))
                .item(MenuItem::new("Billing").icon_svg(CREDIT_CARD))
                .submenu(
                    Submenu::new("Settings")
                        .icon_svg(SETTINGS)
                        .label("Preferences")
                        .item(MenuItem::new("Keyboard Shortcuts").icon_svg(KEYBOARD))
                        .item(MenuItem::new("Language").icon_svg(LANGUAGES))
                        .submenu(
                            Submenu::new("Notifications")
                                .icon_svg(BELL)
                                .label("Notification Types")
                                .item(toggle("Push Notifications", BELL, self.push, cx, |this| &mut this.push))
                                .item(toggle("Email Notifications", MAIL, self.email, cx, |this| &mut this.email)),
                        )
                        .separator()
                        .item(MenuItem::new("Privacy & Security").icon_svg(SHIELD)),
                )
                .separator()
                .item(MenuItem::new("Help & Support").icon_svg(CIRCLE_HELP))
                .item(MenuItem::new("Documentation").icon_svg(FILE_TEXT))
                .separator()
                .item(
                    MenuItem::new("Sign Out")
                        .icon_svg(LOG_OUT)
                        .destructive(true)
                        .shortcut("⇧⌘Q"),
                ),
        )
    }
}

/// A checkbox item that flips the flag `field` picks out.
fn toggle(
    label: &'static str,
    icon: &'static [u8],
    checked: bool,
    cx: &mut Context<DropdownMenuComplex>,
    field: fn(&mut DropdownMenuComplex) -> &mut bool,
) -> MenuItem {
    MenuItem::new(label).icon_svg(icon).checked(checked).on_select(cx.listener(
        move |this, _: &ClickEvent, _, cx| {
            let flag = field(this);
            *flag = !*flag;
            cx.notify();
        },
    ))
}
