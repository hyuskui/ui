//! Avatar
//!
//! Any element can be the trigger. Here an avatar opens the signed-in user's account menu.
//! @order 10

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::avatar::Avatar;
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};

#[derive(Default)]
pub struct DropdownMenuAvatar {
    open: bool,
}

impl Render for DropdownMenuAvatar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().h(px(290.0)).w(px(224.0)).child(
            DropdownMenu::new("dropdown-menu-avatar", self.open)
                .trigger(div().rounded_full().cursor_pointer().child(Avatar::new("LR")))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .label("lee@example.com")
                .separator()
                .item(MenuItem::new("Account"))
                .item(MenuItem::new("Billing"))
                .item(MenuItem::new("Notifications"))
                .separator()
                .item(MenuItem::new("Switch account"))
                .item(MenuItem::new("Sign out")),
        )
    }
}
