//! Icons
//!
//! `icon` puts an icon before an item's label.
//! @order 4

use gpui::{div, prelude::*, px, svg, Context, Hsla, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};
use crate::icons::{CREDIT_CARD, LOG_OUT, SETTINGS, USER};

#[derive(Default)]
pub struct DropdownMenuIcons {
    open: bool,
}

impl Render for DropdownMenuIcons {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let fg = cx.theme().foreground;
        div().h(px(240.0)).w(px(224.0)).child(
            DropdownMenu::new("dropdown-menu-icons", self.open)
                .trigger(Button::new("dropdown-menu-icons-trigger", "Open").variant(ButtonVariant::Outline))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .item(MenuItem::new("Profile").icon(icon(USER, fg)))
                .item(MenuItem::new("Billing").icon(icon(CREDIT_CARD, fg)))
                .item(MenuItem::new("Settings").icon(icon(SETTINGS, fg)))
                .separator()
                .item(MenuItem::new("Log out").icon(icon(LOG_OUT, fg))),
        )
    }
}

fn icon(data: &'static [u8], color: Hsla) -> impl IntoElement {
    svg().data(data).flex_none().size(px(16.0)).text_color(color)
}
