use gpui::{div, prelude::*, px, ClickEvent, Context, Window};

use crate::ui::dropdown_menu::{MenuItem, Submenu};
use crate::ui::menubar::{Menubar, MenubarMenu};

const PROFILES: [&str; 3] = ["Andy", "Benoit", "Luis"];

pub struct AppMenubar {
    open: Option<usize>,
    bookmarks: bool,
    full_urls: bool,
    profile: usize,
}

// Full URLs and Benoit start selected, so `Default` is written out instead of derived.
impl Default for AppMenubar {
    fn default() -> Self {
        Self {
            open: None,
            bookmarks: false,
            full_urls: true,
            profile: 1,
        }
    }
}

impl Render for AppMenubar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut profiles = MenubarMenu::new("Profiles");
        for (ix, name) in PROFILES.into_iter().enumerate() {
            profiles = profiles.item(MenuItem::new(name).radio(self.profile == ix).on_select(cx.listener(
                move |this, _: &ClickEvent, _, cx| {
                    this.profile = ix;
                    cx.notify();
                },
            )));
        }
        let profiles = profiles
            .separator()
            .item(MenuItem::new("Edit...").inset(true))
            .separator()
            .item(MenuItem::new("Add Profile...").inset(true));

        // Top-aligned so the menus have room to open downward in the preview.
        div().h(px(280.0)).w(px(420.0)).child(
            Menubar::new("app-menubar", self.open)
            .width(px(288.0))
            .on_open_change(cx.listener(|this, open: &Option<usize>, _, cx| {
                this.open = *open;
                cx.notify();
            }))
                .menu(
                    MenubarMenu::new("File")
                        .item(MenuItem::new("New Tab").shortcut("⌘T"))
                        .item(MenuItem::new("New Window").shortcut("⌘N"))
                        .item(MenuItem::new("New Incognito Window").disabled(true))
                        .separator()
                        .submenu(
                            Submenu::new("Share")
                                .item(MenuItem::new("Email link"))
                                .item(MenuItem::new("Messages"))
                                .item(MenuItem::new("Notes")),
                        )
                        .separator()
                        .item(MenuItem::new("Print...").shortcut("⌘P")),
                )
                .menu(
                    MenubarMenu::new("Edit")
                        .item(MenuItem::new("Undo").shortcut("⌘Z"))
                        .item(MenuItem::new("Redo").shortcut("⇧⌘Z"))
                        .separator()
                        .submenu(
                            Submenu::new("Find")
                                .item(MenuItem::new("Search the web"))
                                .separator()
                                .item(MenuItem::new("Find..."))
                                .item(MenuItem::new("Find Next"))
                                .item(MenuItem::new("Find Previous")),
                        )
                        .separator()
                        .item(MenuItem::new("Cut"))
                        .item(MenuItem::new("Copy"))
                        .item(MenuItem::new("Paste")),
                )
                .menu(
                    MenubarMenu::new("View")
                        .width(px(176.0))
                        .item(MenuItem::new("Bookmarks Bar").checked(self.bookmarks).on_select(cx.listener(
                            |this, _: &ClickEvent, _, cx| {
                                this.bookmarks = !this.bookmarks;
                                cx.notify();
                            },
                        )))
                        .item(MenuItem::new("Full URLs").checked(self.full_urls).on_select(cx.listener(
                            |this, _: &ClickEvent, _, cx| {
                                this.full_urls = !this.full_urls;
                                cx.notify();
                            },
                        )))
                        .separator()
                        .item(MenuItem::new("Reload").inset(true).shortcut("⌘R"))
                        .item(MenuItem::new("Force Reload").inset(true).shortcut("⇧⌘R").disabled(true))
                        .separator()
                        .item(MenuItem::new("Toggle Fullscreen").inset(true))
                        .separator()
                        .item(MenuItem::new("Hide Sidebar").inset(true)),
                )
                .menu(profiles),
        )
    }
}
