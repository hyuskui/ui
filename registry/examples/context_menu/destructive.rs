//! Destructive
//!
//! `destructive(true)` colors an irreversible action red, apart from the safe ones above it.
//! @order 8
//! @height 288

use gpui::{div, prelude::*, px, App, Context, Window};

use crate::icons::{PENCIL, SHARE_BOX, TRASH};
use crate::theme::ActiveTheme;
use crate::ui::context_menu::ContextMenu;
use crate::ui::dropdown_menu::{MenuItem};

#[derive(Default)]
pub struct ContextMenuDestructive {
    open: bool,
}

impl Render for ContextMenuDestructive {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ContextMenu::new("context-menu-destructive", self.open)
            .trigger(area(cx))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .item(MenuItem::new("Edit").icon_svg(PENCIL))
            .item(MenuItem::new("Share").icon_svg(SHARE_BOX))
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
