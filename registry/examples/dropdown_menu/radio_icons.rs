//! Radio Icons
//!
//! Radio items take an `icon` too, here one per payment method.
//! @order 8

use gpui::{div, prelude::*, px, ClickEvent, Context, Window};

use crate::icons::{BUILDING_2, CREDIT_CARD, WALLET};
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};

const METHODS: [(&str, &[u8]); 3] =
    [("Credit Card", CREDIT_CARD), ("PayPal", WALLET), ("Bank Transfer", BUILDING_2)];

#[derive(Default)]
pub struct DropdownMenuRadioIcons {
    open: bool,
    method: usize,
}

impl Render for DropdownMenuRadioIcons {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut menu = DropdownMenu::new("dropdown-menu-radio-icons", self.open)
            .trigger(
                Button::new("dropdown-menu-radio-icons-trigger", "Payment Method")
                    .variant(ButtonVariant::Outline).expanded(self.open),
            )
            // `min-w-56`, wider than the trigger.
            .width(px(224.0))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .label("Select Payment Method");
        for (ix, (label, data)) in METHODS.into_iter().enumerate() {
            menu = menu.item(
                MenuItem::new(label)
                    .icon_svg(data)
                    .radio(self.method == ix)
                    .on_select(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.method = ix;
                        cx.notify();
                    })),
            );
        }
        div().h(px(170.0)).w(px(240.0)).child(menu)
    }
}
