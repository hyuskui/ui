//! Complex
//!
//! Groups, icons, shortcuts, checkbox items and a submenu together in one menu.
//! @order 11

use gpui::{div, prelude::*, px, svg, ClickEvent, Context, Hsla, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem, Submenu};
use crate::icons::{CREDIT_CARD, LOG_OUT, MAIL, MESSAGE_SQUARE, PLUS, USER, USERS, USER_PLUS};

#[derive(Default)]
pub struct DropdownMenuComplex {
    open: bool,
    show_status: bool,
}

impl Render for DropdownMenuComplex {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (fg, destructive) = (cx.theme().foreground, cx.theme().destructive);
        // Sized so the menu opens downward and its submenu fits beside it in the preview.
        div().h(px(440.0)).w(px(480.0)).child(
            DropdownMenu::new("dropdown-menu-complex", self.open)
                .trigger(Button::new("dropdown-menu-complex-trigger", "Complex menu").variant(ButtonVariant::Outline))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .label("My account")
                .item(MenuItem::new("Profile").icon(icon(USER, fg)).shortcut("Shift+Ctrl+P"))
                .item(MenuItem::new("Billing").icon(icon(CREDIT_CARD, fg)).shortcut("Ctrl+B"))
                .item(
                    MenuItem::new("Show status")
                        .checked(self.show_status)
                        .on_select(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.show_status = !this.show_status;
                            cx.notify();
                        })),
                )
                .separator()
                .label("Team")
                .item(MenuItem::new("Members").icon(icon(USERS, fg)))
                .submenu(
                    Submenu::new("Invite users")
                        .icon(icon(USER_PLUS, fg))
                        .item(MenuItem::new("Email").icon(icon(MAIL, fg)))
                        .item(MenuItem::new("Message").icon(icon(MESSAGE_SQUARE, fg)))
                        .separator()
                        .item(MenuItem::new("More...").icon(icon(PLUS, fg))),
                )
                .item(MenuItem::new("New team").icon(icon(PLUS, fg)).shortcut("Ctrl+T"))
                .separator()
                .item(MenuItem::new("Log out").icon(icon(LOG_OUT, destructive)).destructive(true)),
        )
    }
}

fn icon(data: &'static [u8], color: Hsla) -> impl IntoElement {
    svg().data(data).flex_none().size(px(16.0)).text_color(color)
}
