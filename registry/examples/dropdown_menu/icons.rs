//! Icons
//!
//! `icon` puts an icon before an item's label.
//! @order 4

use gpui::{div, prelude::*, px, Context, Window};

use crate::icons::{CREDIT_CARD, LOG_OUT, SETTINGS, USER};
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};

#[derive(Default)]
pub struct DropdownMenuIcons {
    open: bool,
}

impl Render for DropdownMenuIcons {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().h(px(190.0)).w(px(224.0)).child(
            DropdownMenu::new("dropdown-menu-icons", self.open)
                .trigger(Button::new("dropdown-menu-icons-trigger", "Open").variant(ButtonVariant::Outline).expanded(self.open))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .item(MenuItem::new("Profile").icon_svg(USER))
                .item(MenuItem::new("Billing").icon_svg(CREDIT_CARD))
                .item(MenuItem::new("Settings").icon_svg(SETTINGS))
                .separator()
                .item(MenuItem::new("Log out").icon_svg(LOG_OUT).destructive(true)),
        )
    }
}
