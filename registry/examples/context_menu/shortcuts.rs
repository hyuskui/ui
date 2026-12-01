//! Shortcuts
//!
//! `shortcut` shows a key hint at the right of an item. It is display only: bind the keys in
//! your app.
//! @order 3
//! @height 288

use gpui::{div, prelude::*, px, App, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::context_menu::ContextMenu;
use crate::ui::dropdown_menu::{MenuItem};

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
            .item(MenuItem::new("Back").shortcut("⌘["))
            .item(MenuItem::new("Forward").shortcut("⌘]").disabled(true))
            .item(MenuItem::new("Reload").shortcut("⌘R"))
            .separator()
            .item(MenuItem::new("Save").shortcut("⌘S"))
            .item(MenuItem::new("Save As...").shortcut("⇧⌘S"))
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
