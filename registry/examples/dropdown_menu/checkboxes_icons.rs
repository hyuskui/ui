//! Checkboxes Icons
//!
//! Checkbox items take an `icon` too, so each notification channel shows what it is.
//! @order 6

use gpui::{div, prelude::*, px, svg, ClickEvent, Context, Hsla, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};
use crate::icons::{BELL, MAIL, MESSAGE_SQUARE};

const CHANNELS: [(&str, &[u8]); 3] = [("Email", MAIL), ("SMS", MESSAGE_SQUARE), ("Push", BELL)];

pub struct DropdownMenuCheckboxesIcons {
    open: bool,
    enabled: [bool; 3],
}

// Email starts on, so `Default` is written out instead of derived.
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
        let fg = cx.theme().foreground;
        let menu = DropdownMenu::new("dropdown-menu-checkboxes-icons", self.open)
            .trigger(
                Button::new("dropdown-menu-checkboxes-icons-trigger", "Notifications")
                    .variant(ButtonVariant::Outline),
            )
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .label("Notify me by")
            .separator();
        let menu = CHANNELS.iter().enumerate().fold(menu, |menu, (ix, &(name, data))| {
            menu.item(
                MenuItem::new(name)
                    .icon(icon(data, fg))
                    .checked(self.enabled[ix])
                    .on_select(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.enabled[ix] = !this.enabled[ix];
                        cx.notify();
                    })),
            )
        });
        div().h(px(220.0)).w(px(224.0)).child(menu)
    }
}

fn icon(data: &'static [u8], color: Hsla) -> impl IntoElement {
    svg().data(data).flex_none().size(px(16.0)).text_color(color)
}
