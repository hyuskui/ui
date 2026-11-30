//! Checkboxes
//!
//! `checked` turns an item into a checkbox. The menu stays open so several can be toggled.
//! @order 6

use gpui::{div, prelude::*, px, App, ClickEvent, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::context_menu::ContextMenu;
use crate::ui::dropdown_menu::MenuItem;

pub struct ContextMenuCheckboxes {
    open: bool,
    bookmarks_bar: bool,
    full_urls: bool,
    developer_tools: bool,
}

// The bookmarks bar starts on, so `Default` is written out instead of derived.
impl Default for ContextMenuCheckboxes {
    fn default() -> Self {
        Self {
            open: false,
            bookmarks_bar: true,
            full_urls: false,
            developer_tools: false,
        }
    }
}

impl Render for ContextMenuCheckboxes {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ContextMenu::new("context-menu-checkboxes", self.open)
            .trigger(area(cx))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .label("View")
            .separator()
            .item(
                MenuItem::new("Show bookmarks bar")
                    .checked(self.bookmarks_bar)
                    .on_select(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.bookmarks_bar = !this.bookmarks_bar;
                        cx.notify();
                    })),
            )
            .item(
                MenuItem::new("Show full URLs")
                    .checked(self.full_urls)
                    .on_select(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.full_urls = !this.full_urls;
                        cx.notify();
                    })),
            )
            .item(
                MenuItem::new("Show developer tools")
                    .checked(self.developer_tools)
                    .on_select(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.developer_tools = !this.developer_tools;
                        cx.notify();
                    })),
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
