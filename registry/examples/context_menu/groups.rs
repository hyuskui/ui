//! Groups
//!
//! `label` and `separator` split related actions into titled groups.
//! @order 4

use gpui::{div, prelude::*, px, App, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::context_menu::ContextMenu;
use crate::ui::dropdown_menu::MenuItem;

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
            .item(MenuItem::new("New file").shortcut("Ctrl+N"))
            .item(MenuItem::new("Open file").shortcut("Ctrl+O"))
            .item(MenuItem::new("Save").shortcut("Ctrl+S"))
            .separator()
            .label("Edit")
            .item(MenuItem::new("Undo").shortcut("Ctrl+Z"))
            .item(MenuItem::new("Redo").shortcut("Ctrl+Y"))
            .separator()
            .item(MenuItem::new("Delete").destructive(true))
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
