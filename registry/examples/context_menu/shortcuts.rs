//! Shortcuts
//!
//! `shortcut` shows a key hint at the right of an item. It is display only: bind the keys in
//! your app.
//! @order 3

use gpui::{div, prelude::*, px, App, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::context_menu::ContextMenu;
use crate::ui::dropdown_menu::MenuItem;

#[derive(Default)]
pub struct ContextMenuShortcuts {
    open: bool,
}

impl Render for ContextMenuShortcuts {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ContextMenu::new("context-menu-shortcuts", self.open)
            .trigger(area(cx))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .item(MenuItem::new("Back").shortcut("Alt+Left"))
            .item(MenuItem::new("Forward").shortcut("Alt+Right"))
            .item(MenuItem::new("Reload").shortcut("Ctrl+R"))
            .separator()
            .item(MenuItem::new("Save page as...").shortcut("Ctrl+S"))
            .item(MenuItem::new("Print...").shortcut("Ctrl+P"))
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
