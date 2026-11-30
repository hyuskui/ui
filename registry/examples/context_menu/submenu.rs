//! Submenu
//!
//! `submenu` adds a row that opens a nested `Submenu` to its right when hovered.
//! @order 2

use gpui::{div, prelude::*, px, App, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::context_menu::ContextMenu;
use crate::ui::dropdown_menu::{MenuItem, Submenu};

#[derive(Default)]
pub struct ContextMenuSubmenu {
    open: bool,
}

impl Render for ContextMenuSubmenu {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Wide enough for the submenu to open beside the menu inside the preview.
        div().w(px(560.0)).child(
            ContextMenu::new("context-menu-submenu", self.open)
                .trigger(area(cx))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .item(MenuItem::new("Back"))
                .item(MenuItem::new("Forward"))
                .item(MenuItem::new("Reload"))
                .submenu(
                    Submenu::new("More tools")
                        .item(MenuItem::new("Save page as..."))
                        .item(MenuItem::new("Create shortcut..."))
                        .item(MenuItem::new("Name window..."))
                        .separator()
                        .item(MenuItem::new("Developer tools")),
                )
                .separator()
                .item(MenuItem::new("Delete").destructive(true)),
        )
    }
}

fn area(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .w(px(300.0))
        .h(px(150.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme.radius)
        .border_1()
        .border_dashed()
        .border_color(theme.border)
        .text_sm()
        .child("Right click here")
}
