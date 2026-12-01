//! Basic
//!
//! A button that opens a menu of labelled groups split by separators.
//! @order 1

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};

#[derive(Default)]
pub struct DropdownMenuBasic {
    open: bool,
}

impl Render for DropdownMenuBasic {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().h(px(260.0)).w(px(224.0)).child(
            DropdownMenu::new("dropdown-menu-basic", self.open)
                .trigger(Button::new("dropdown-menu-basic-trigger", "Open").variant(ButtonVariant::Outline).expanded(self.open))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .label("My Account")
                .item(MenuItem::new("Profile"))
                .item(MenuItem::new("Billing"))
                .item(MenuItem::new("Settings"))
                .separator()
                .item(MenuItem::new("GitHub"))
                .item(MenuItem::new("Support"))
                .item(MenuItem::new("API").disabled(true)),
        )
    }
}
