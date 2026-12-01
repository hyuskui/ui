use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem, Submenu};

#[derive(Default)]
pub struct AccountMenuView {
    open: bool,
}

impl Render for AccountMenuView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Top-aligned with room below for the menu and beside it for the submenu.
        div().h(px(380.0)).w(px(280.0)).child(
            DropdownMenu::new("account-menu", self.open)
                .trigger(Button::new("account-trigger", "Open").variant(ButtonVariant::Outline).expanded(self.open))
                .width(px(160.0))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .label("My Account")
                .item(MenuItem::new("Profile").shortcut("⇧⌘P"))
                .item(MenuItem::new("Billing").shortcut("⌘B"))
                .item(MenuItem::new("Settings").shortcut("⌘S"))
                .separator()
                .item(MenuItem::new("Team"))
                .submenu(
                    Submenu::new("Invite users")
                        .item(MenuItem::new("Email"))
                        .item(MenuItem::new("Message"))
                        .separator()
                        .item(MenuItem::new("More...")),
                )
                .item(MenuItem::new("New Team").shortcut("⌘+T"))
                .separator()
                .item(MenuItem::new("GitHub"))
                .item(MenuItem::new("Support"))
                .item(MenuItem::new("API").disabled(true))
                .separator()
                .item(MenuItem::new("Log out").shortcut("⇧⌘Q")),
        )
    }
}
