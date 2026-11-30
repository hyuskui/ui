//! Destructive
//!
//! `destructive(true)` colors an irreversible action red, apart from the safe ones above it.
//! @order 8

use gpui::{div, prelude::*, px, svg, App, Context, Hsla, Window};

use crate::theme::ActiveTheme;
use crate::ui::context_menu::ContextMenu;
use crate::ui::dropdown_menu::MenuItem;
use crate::icons::{ARCHIVE, PENCIL, SHARE, TRASH_2};

#[derive(Default)]
pub struct ContextMenuDestructive {
    open: bool,
}

impl Render for ContextMenuDestructive {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (fg, destructive) = (cx.theme().foreground, cx.theme().destructive);
        ContextMenu::new("context-menu-destructive", self.open)
            .trigger(area(cx))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .item(MenuItem::new("Edit").icon(icon(PENCIL, fg)))
            .item(MenuItem::new("Share").icon(icon(SHARE, fg)))
            .item(MenuItem::new("Archive").icon(icon(ARCHIVE, fg)))
            .separator()
            .item(MenuItem::new("Delete").icon(icon(TRASH_2, destructive)).destructive(true))
    }
}

fn icon(data: &'static [u8], color: Hsla) -> impl IntoElement {
    svg().data(data).flex_none().size(px(16.0)).text_color(color)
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
