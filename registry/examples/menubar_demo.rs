use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::dropdown_menu::MenuItem;
use crate::ui::menubar::{Menubar, MenubarMenu};

#[derive(Default)]
pub struct AppMenubar {
    open: Option<usize>,
}

impl Render for AppMenubar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Top-aligned so the menus have room to open downward in the preview.
        div().h(px(300.0)).flex().items_start().child(
            Menubar::new("app-menubar", self.open)
                .on_open_change(cx.listener(|this, open: &Option<usize>, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .menu(
                    MenubarMenu::new("File")
                        .item(MenuItem::new("New Tab").shortcut("Ctrl+T"))
                        .item(MenuItem::new("New Window").shortcut("Ctrl+N"))
                        .item(MenuItem::new("New Incognito Window").disabled(true))
                        .separator()
                        .item(MenuItem::new("Share"))
                        .separator()
                        .item(MenuItem::new("Print...").shortcut("Ctrl+P")),
                )
                .menu(
                    MenubarMenu::new("Edit")
                        .item(MenuItem::new("Undo").shortcut("Ctrl+Z"))
                        .item(MenuItem::new("Redo").shortcut("Ctrl+Y"))
                        .separator()
                        .item(MenuItem::new("Cut"))
                        .item(MenuItem::new("Copy"))
                        .item(MenuItem::new("Paste")),
                )
                .menu(
                    MenubarMenu::new("View")
                        .item(MenuItem::new("Reload").shortcut("Ctrl+R"))
                        .item(MenuItem::new("Force Reload").shortcut("Ctrl+Shift+R").disabled(true))
                        .separator()
                        .item(MenuItem::new("Toggle Fullscreen"))
                        .separator()
                        .item(MenuItem::new("Hide Sidebar")),
                )
                .menu(
                    MenubarMenu::new("Profiles")
                        .label("Switch profile")
                        .item(MenuItem::new("Andy"))
                        .item(MenuItem::new("Benoit"))
                        .item(MenuItem::new("Luis"))
                        .separator()
                        .item(MenuItem::new("Edit...")),
                ),
        )
    }
}
