//! Submenu
//!
//! `submenu` adds a row that opens a nested `Submenu` to its right when hovered.
//! @order 2

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem, Submenu};

#[derive(Default)]
pub struct DropdownMenuSubmenu {
    open: bool,
}

impl Render for DropdownMenuSubmenu {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Wide enough for the submenu to open beside the menu inside the preview.
        div().h(px(260.0)).w(px(460.0)).child(
            DropdownMenu::new("dropdown-menu-submenu", self.open)
                .trigger(Button::new("dropdown-menu-submenu-trigger", "Open").variant(ButtonVariant::Outline))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .item(MenuItem::new("Team"))
                .submenu(
                    Submenu::new("Invite users")
                        .item(MenuItem::new("Email"))
                        .item(MenuItem::new("Message"))
                        .separator()
                        .item(MenuItem::new("More...")),
                )
                .item(MenuItem::new("New team").shortcut("Ctrl+T")),
        )
    }
}
