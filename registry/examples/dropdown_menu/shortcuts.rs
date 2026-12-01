//! Shortcuts
//!
//! `shortcut` shows a key hint at the right of an item. It is display only: bind the keys in
//! your app.
//! @order 3

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};

#[derive(Default)]
pub struct DropdownMenuShortcuts {
    open: bool,
}

impl Render for DropdownMenuShortcuts {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().h(px(200.0)).w(px(224.0)).child(
            DropdownMenu::new("dropdown-menu-shortcuts", self.open)
                .trigger(Button::new("dropdown-menu-shortcuts-trigger", "Open").variant(ButtonVariant::Outline).expanded(self.open))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .label("My Account")
                .item(MenuItem::new("Profile").shortcut("⇧⌘P"))
                .item(MenuItem::new("Billing").shortcut("⌘B"))
                .item(MenuItem::new("Settings").shortcut("⌘S"))
                .separator()
                .item(MenuItem::new("Log out").shortcut("⇧⌘Q")),
        )
    }
}
