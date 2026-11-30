//! Destructive
//!
//! `destructive(true)` colors an irreversible action red, apart from the safe ones above it.
//! @order 9

use gpui::{div, prelude::*, px, svg, Context, Hsla, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};
use crate::icons::{PENCIL, SHARE, TRASH_2};

#[derive(Default)]
pub struct DropdownMenuDestructive {
    open: bool,
}

impl Render for DropdownMenuDestructive {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (fg, destructive) = (cx.theme().foreground, cx.theme().destructive);
        div().h(px(200.0)).w(px(224.0)).child(
            DropdownMenu::new("dropdown-menu-destructive", self.open)
                .trigger(Button::new("dropdown-menu-destructive-trigger", "Actions").variant(ButtonVariant::Outline))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .item(MenuItem::new("Edit").icon(icon(PENCIL, fg)))
                .item(MenuItem::new("Share").icon(icon(SHARE, fg)))
                .separator()
                .item(MenuItem::new("Delete").icon(icon(TRASH_2, destructive)).destructive(true)),
        )
    }
}

fn icon(data: &'static [u8], color: Hsla) -> impl IntoElement {
    svg().data(data).flex_none().size(px(16.0)).text_color(color)
}
