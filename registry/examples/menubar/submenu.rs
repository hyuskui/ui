//! Submenu
//!
//! `submenu` adds a row that opens a nested `Submenu` to its right when hovered.
//! @order 3

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::dropdown_menu::{MenuItem, Submenu};
use crate::ui::menubar::{Menubar, MenubarMenu};

#[derive(Default)]
pub struct MenubarSubmenu {
    open: Option<usize>,
}

impl Render for MenubarSubmenu {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Wide enough for a submenu to open beside its menu inside the preview.
        div().h(px(260.0)).w(px(360.0)).child(
            Menubar::new("menubar-submenu", self.open)
            .width(px(288.0))
            .on_open_change(cx.listener(|this, open: &Option<usize>, _, cx| {
                this.open = *open;
                cx.notify();
            }))
                .menu(
                    MenubarMenu::new("File")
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
                                .item(MenuItem::new("Find..."))
                                .item(MenuItem::new("Find Next"))
                                .item(MenuItem::new("Find Previous")),
                        )
                        .separator()
                        .item(MenuItem::new("Cut"))
                        .item(MenuItem::new("Copy"))
                        .item(MenuItem::new("Paste")),
                ),
        )
    }
}
