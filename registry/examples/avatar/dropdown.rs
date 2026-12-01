//! Dropdown
//!
//! An avatar in a round ghost button opens the account menu.
//! @order 8

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::avatar::Avatar;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};

#[derive(Default)]
pub struct AvatarDropdown {
    open: bool,
}

impl Render for AvatarDropdown {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Tall enough for the menu to open downward inside the preview.
        div().h(px(200.0)).child(
            DropdownMenu::new("avatar-dropdown", self.open)
                .trigger(
                    Button::new("avatar-dropdown-trigger", "")
                        .variant(ButtonVariant::Ghost)
                        .icon_only()
                        .rounded_full()
                        .leading(
                            Avatar::new("CN")
                                .src("https://avatars.githubusercontent.com/u/124599?v=4"),
                        ),
                )
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .width(px(128.0))
                .item(MenuItem::new("Profile"))
                .item(MenuItem::new("Billing"))
                .item(MenuItem::new("Settings"))
                .separator()
                .item(MenuItem::new("Log out").destructive(true)),
        )
    }
}
