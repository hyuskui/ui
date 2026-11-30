//! Radio Icons
//!
//! Radio items take an `icon` too, here one per payment method.
//! @order 8

use gpui::{div, prelude::*, px, svg, ClickEvent, Context, Hsla, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};
use crate::icons::{CREDIT_CARD, LANDMARK, WALLET};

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
