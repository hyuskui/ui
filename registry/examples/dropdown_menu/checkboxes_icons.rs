//! Checkboxes Icons
//!
//! Checkbox items take an `icon` too, so each notification channel shows what it is.
//! @order 6

use gpui::{div, prelude::*, px, ClickEvent, Context, Window};

use crate::icons::{BELL, MAIL, MESSAGE_SQUARE};
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};

const CHANNELS: [(&str, &[u8]); 3] = [
    ("Email notifications", MAIL),
    ("SMS notifications", MESSAGE_SQUARE),
    ("Push notifications", BELL),
];

pub struct DropdownMenuCheckboxesIcons {
    open: bool,
    enabled: [bool; 3],
}

// Email and push start on, so `Default` is written out instead of derived.
impl Default for DropdownMenuCheckboxesIcons {
    fn default() -> Self {
        Self {
            open: false,
            enabled: [true, false, true],
        }
    }
}

impl Render for DropdownMenuCheckboxesIcons {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut menu = DropdownMenu::new("dropdown-menu-checkboxes-icons", self.open)
            .trigger(
                Button::new("dropdown-menu-checkboxes-icons-trigger", "Notifications")
                    .variant(ButtonVariant::Outline).expanded(self.open),
            )
            .width(px(192.0))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .label("Notification Preferences");
        for (ix, (label, data)) in CHANNELS.into_iter().enumerate() {
            menu = menu.item(
                MenuItem::new(label)
                    .icon_svg(data)
                    .checked(self.enabled[ix])
                    .on_select(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.enabled[ix] = !this.enabled[ix];
                        cx.notify();
                    })),
            );
        }
        div().h(px(170.0)).w(px(224.0)).child(menu)
    }
}
