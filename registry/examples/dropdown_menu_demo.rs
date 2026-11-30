use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};

#[derive(Default)]
pub struct AccountMenuView {
    open: bool,
}

impl Render for AccountMenuView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Top-aligned so the menu has room to open downward in the preview.
        div().h(px(300.0)).w(px(224.0)).child(
            DropdownMenu::new("account-menu", self.open)
                .trigger(Button::new("account-trigger", "My account").variant(ButtonVariant::Outline))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .label("ada@hyuskui.com")
                .separator()
                .item(MenuItem::new("Profile").shortcut("Ctrl+P"))
                .item(MenuItem::new("Billing").shortcut("Ctrl+B"))
                .item(MenuItem::new("Team").disabled(true))
                .separator()
                .item(MenuItem::new("Log out").destructive(true).on_select(|_, _, _| {
                    println!("logged out");
                })),
        )
    }
}
