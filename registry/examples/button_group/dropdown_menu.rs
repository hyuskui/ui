//! Dropdown Menu
//!
//! A split button whose chevron opens a `DropdownMenu`. The whole group is the menu's trigger, so
//! the main action calls `cx.stop_propagation()` to keep its click from opening the menu.
//! @order 6

use gpui::{div, prelude::*, px, svg, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::button_group::{ButtonGroup, GroupButton};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};
use crate::ui::popover::Align;

const CHEVRON_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"#;

#[derive(Default)]
pub struct ButtonGroupDropdownMenu {
    open: bool,
}

impl Render for ButtonGroupDropdownMenu {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let fg = cx.theme().foreground;
        // Tall enough for the menu to open downward inside the preview.
        div().h(px(220.0)).child(
            DropdownMenu::new("follow-menu", self.open)
                .align(Align::End)
                .width(px(192.0))
                .trigger(
                    ButtonGroup::new("follow")
                        .child(GroupButton::new("Follow").on_click(|_, _, cx| {
                            cx.stop_propagation();
                            println!("followed");
                        }))
                        .child(
                            GroupButton::new("")
                                .icon_only()
                                .leading(svg().data(CHEVRON_DOWN).flex_none().size(px(16.0)).text_color(fg)),
                        ),
                )
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .item(MenuItem::new("Mute conversation"))
                .item(MenuItem::new("Mark as read"))
                .item(MenuItem::new("Report conversation"))
                .separator()
                .item(MenuItem::new("Block user").destructive(true)),
        )
    }
}
