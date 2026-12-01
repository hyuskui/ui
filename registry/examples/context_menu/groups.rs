//! Groups
//!
//! `label` and `separator` split related actions into titled groups.
//! @order 4
//! @height 288

use gpui::{div, prelude::*, px, App, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::context_menu::ContextMenu;
use crate::ui::dropdown_menu::{MenuItem};

#[derive(Default)]
pub struct ContextMenuGroups {
    open: bool,
}

impl Render for ContextMenuGroups {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ContextMenu::new("context-menu-groups", self.open)
            .trigger(area(cx))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .label("File")
            .item(MenuItem::new("New File").shortcut("⌘N"))
            .item(MenuItem::new("Open File").shortcut("⌘O"))
            .item(MenuItem::new("Save").shortcut("⌘S"))
            .separator()
            .label("Edit")
            .item(MenuItem::new("Undo").shortcut("⌘Z"))
            .item(MenuItem::new("Redo").shortcut("⇧⌘Z"))
            .separator()
            .item(MenuItem::new("Cut").shortcut("⌘X"))
            .item(MenuItem::new("Copy").shortcut("⌘C"))
            .item(MenuItem::new("Paste").shortcut("⌘V"))
            .separator()
            .item(MenuItem::new("Delete").shortcut("⌫").destructive(true))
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
