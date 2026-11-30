//! Icons
//!
//! `icon` puts an icon before an item's label.
//! @order 5

use gpui::{div, prelude::*, px, svg, App, Context, Hsla, Window};

use crate::theme::ActiveTheme;
use crate::ui::context_menu::ContextMenu;
use crate::ui::dropdown_menu::MenuItem;
use crate::icons::{CLIPBOARD, COPY, SCISSORS, TRASH_2};

#[derive(Default)]
pub struct ContextMenuIcons {
    open: bool,
}

impl Render for ContextMenuIcons {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (fg, destructive) = (cx.theme().foreground, cx.theme().destructive);
        ContextMenu::new("context-menu-icons", self.open)
            .trigger(area(cx))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .item(MenuItem::new("Copy").icon(icon(COPY, fg)))
            .item(MenuItem::new("Cut").icon(icon(SCISSORS, fg)))
            .item(MenuItem::new("Paste").icon(icon(CLIPBOARD, fg)))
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
