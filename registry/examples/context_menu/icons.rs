//! Icons
//!
//! `icon` puts an icon before an item's label.
//! @order 5
//! @height 288

use gpui::{div, prelude::*, px, App, Context, Window};

use crate::icons::{CLIPBOARD_PASTE, COPY, SCISSORS, TRASH};
use crate::theme::ActiveTheme;
use crate::ui::context_menu::ContextMenu;
use crate::ui::dropdown_menu::{MenuItem};

#[derive(Default)]
pub struct ContextMenuIcons {
    open: bool,
}

impl Render for ContextMenuIcons {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ContextMenu::new("context-menu-icons", self.open)
            .trigger(area(cx))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .item(MenuItem::new("Copy").icon_svg(COPY))
            .item(MenuItem::new("Cut").icon_svg(SCISSORS))
            .item(MenuItem::new("Paste").icon_svg(CLIPBOARD_PASTE))
            .separator()
            .item(MenuItem::new("Delete").icon_svg(TRASH).destructive(true))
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
