//! Checkboxes
//!
//! `checked` turns an item into a checkbox. The menu stays open so several can be toggled.
//! @order 5

use gpui::{div, prelude::*, px, ClickEvent, Context, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};

pub struct DropdownMenuCheckboxes {
    open: bool,
    status_bar: bool,
    panel: bool,
}

// The status bar starts shown, so `Default` is written out instead of derived.
impl Default for DropdownMenuCheckboxes {
    fn default() -> Self {
        Self {
            open: false,
            status_bar: true,
            panel: false,
        }
    }
}

impl Render for DropdownMenuCheckboxes {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().h(px(220.0)).w(px(224.0)).child(
            DropdownMenu::new("dropdown-menu-checkboxes", self.open)
                .trigger(Button::new("dropdown-menu-checkboxes-trigger", "Open").variant(ButtonVariant::Outline))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .label("Appearance")
                .separator()
                .item(
                    MenuItem::new("Status bar")
                        .checked(self.status_bar)
                        .on_select(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.status_bar = !this.status_bar;
                            cx.notify();
                        })),
                )
                .item(MenuItem::new("Activity bar").checked(false).disabled(true))
                .item(
                    MenuItem::new("Panel")
                        .checked(self.panel)
                        .on_select(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.panel = !this.panel;
                            cx.notify();
                        })),
                ),
        )
    }
}
