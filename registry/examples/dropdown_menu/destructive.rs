//! Destructive
//!
//! `destructive(true)` colors an irreversible action red, apart from the safe ones above it.
//! @order 9
//! @height 288

use gpui::{div, prelude::*, Context, Window};

use crate::icons::{PENCIL, SHARE_BOX, TRASH};
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};

#[derive(Default)]
pub struct DropdownMenuDestructive {
    open: bool,
}

impl Render for DropdownMenuDestructive {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().child(
            DropdownMenu::new("dropdown-menu-destructive", self.open)
                .trigger(Button::new("dropdown-menu-destructive-trigger", "Actions").variant(ButtonVariant::Outline).expanded(self.open))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .item(MenuItem::new("Edit").icon_svg(PENCIL))
                .item(MenuItem::new("Share").icon_svg(SHARE_BOX))
                .separator()
                .item(MenuItem::new("Delete").icon_svg(TRASH).destructive(true)),
        )
    }
}
