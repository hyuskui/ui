//! Submenu
//!
//! `submenu` adds a row that opens a nested `Submenu` to its right when hovered.
//! @order 2
//! @height 288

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
        ContextMenu::new("context-menu-submenu", self.open)
            .trigger(area(cx))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .item(MenuItem::new("Copy").shortcut("⌘C"))
            .item(MenuItem::new("Cut").shortcut("⌘X"))
            .submenu(
                Submenu::new("More Tools")
                    .item(MenuItem::new("Save Page..."))
                    .item(MenuItem::new("Create Shortcut..."))
                    .item(MenuItem::new("Name Window..."))
                    .separator()
                    .item(MenuItem::new("Developer Tools"))
                    .separator()
                    .item(MenuItem::new("Delete").destructive(true)),
            )
    }
}

/// `aspect-video w-full max-w-xs rounded-xl border border-dashed text-sm`.
fn area(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .w(px(320.0))
        .h(px(180.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme.radius_xl())
        .border_1()
        .border_dashed()
        .border_color(theme.border)
        .text_sm()
        .child("Right click here")
}
