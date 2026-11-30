//! Icons
//!
//! `icon` puts an icon before an item's label.
//! @order 5

use gpui::{div, prelude::*, px, svg, App, Context, Hsla, Window};

use crate::theme::ActiveTheme;
use crate::ui::context_menu::ContextMenu;
use crate::ui::dropdown_menu::MenuItem;

const COPY: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/></svg>"#;
const CUT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="6" cy="6" r="3"/><path d="M8.12 8.12 12 12"/><path d="M20 4 8.12 15.88"/><circle cx="6" cy="18" r="3"/><path d="M14.8 14.8 20 20"/></svg>"#;
const CLIPBOARD: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="8" height="4" x="8" y="2" rx="1" ry="1"/><path d="M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2"/></svg>"#;
const TRASH: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/></svg>"#;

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
            .item(MenuItem::new("Cut").icon(icon(CUT, fg)))
            .item(MenuItem::new("Paste").icon(icon(CLIPBOARD, fg)))
            .separator()
            .item(MenuItem::new("Delete").icon(icon(TRASH, destructive)).destructive(true))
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
