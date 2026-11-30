//! Radio Icons
//!
//! Radio items take an `icon` too, here one per payment method.
//! @order 8

use gpui::{div, prelude::*, px, svg, ClickEvent, Context, Hsla, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};

const CREDIT_CARD: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="20" height="14" x="2" y="5" rx="2"/><line x1="2" x2="22" y1="10" y2="10"/></svg>"#;
const WALLET: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M19 7V4a1 1 0 0 0-1-1H5a2 2 0 0 0 0 4h15a1 1 0 0 1 1 1v4h-3a2 2 0 0 0 0 4h3a1 1 0 0 0 1-1v-2a1 1 0 0 0-1-1"/><path d="M3 5v14a2 2 0 0 0 2 2h15a1 1 0 0 0 1-1v-4"/></svg>"#;
const LANDMARK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="3" x2="21" y1="22" y2="22"/><line x1="6" x2="6" y1="18" y2="11"/><line x1="10" x2="10" y1="18" y2="11"/><line x1="14" x2="14" y1="18" y2="11"/><line x1="18" x2="18" y1="18" y2="11"/><polygon points="12 2 20 7 4 7"/></svg>"#;

const METHODS: [(&str, &[u8]); 3] =
    [("Credit card", CREDIT_CARD), ("Wallet", WALLET), ("Bank transfer", LANDMARK)];

#[derive(Default)]
pub struct DropdownMenuRadioIcons {
    open: bool,
    method: usize,
}

impl Render for DropdownMenuRadioIcons {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let fg = cx.theme().foreground;
        let menu = DropdownMenu::new("dropdown-menu-radio-icons", self.open)
            .trigger(
                Button::new("dropdown-menu-radio-icons-trigger", "Payment method")
                    .variant(ButtonVariant::Outline),
            )
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .label("Pay with")
            .separator();
        let menu = METHODS.iter().enumerate().fold(menu, |menu, (ix, &(name, data))| {
            menu.item(
                MenuItem::new(name)
                    .icon(icon(data, fg))
                    .radio(self.method == ix)
                    .on_select(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.method = ix;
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
