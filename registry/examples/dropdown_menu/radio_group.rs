//! Radio Group
//!
//! `radio` marks one option of a group with a dot. The view keeps which one is chosen.
//! @order 7

use gpui::{div, prelude::*, px, ClickEvent, Context, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};

const POSITIONS: [&str; 3] = ["Top", "Bottom", "Right"];

pub struct DropdownMenuRadioGroup {
    open: bool,
    position: usize,
}

// The panel starts at the bottom, so `Default` is written out instead of derived.
impl Default for DropdownMenuRadioGroup {
    fn default() -> Self {
        Self { open: false, position: 1 }
    }
}

impl Render for DropdownMenuRadioGroup {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let menu = DropdownMenu::new("dropdown-menu-radio-group", self.open)
            .trigger(Button::new("dropdown-menu-radio-group-trigger", "Open").variant(ButtonVariant::Outline))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .label("Panel position")
            .separator();
        let menu = POSITIONS.iter().enumerate().fold(menu, |menu, (ix, name)| {
            menu.item(
                MenuItem::new(*name)
                    .radio(self.position == ix)
                    .on_select(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.position = ix;
                        cx.notify();
                    })),
            )
        });
        div().h(px(220.0)).w(px(224.0)).child(menu)
    }
}
