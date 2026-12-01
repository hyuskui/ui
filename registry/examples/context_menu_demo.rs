use gpui::{div, prelude::*, px, App, ClickEvent, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::context_menu::ContextMenu;
use crate::ui::dropdown_menu::{MenuItem, Submenu};

const PEOPLE: [&str; 2] = ["Pedro Duarte", "Colm Tuite"];

pub struct CanvasView {
    open: bool,
    bookmarks: bool,
    full_urls: bool,
    person: usize,
}

// Bookmarks start shown, so `Default` is written out instead of derived.
impl Default for CanvasView {
    fn default() -> Self {
        Self {
            open: false,
            bookmarks: true,
            full_urls: false,
            person: 0,
        }
    }
}

impl Render for CanvasView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut menu = ContextMenu::new("canvas-menu", self.open)
            .trigger(area(cx))
            .width(px(192.0))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .item(MenuItem::new("Back").shortcut("⌘["))
            .item(MenuItem::new("Forward").shortcut("⌘]").disabled(true))
            .item(MenuItem::new("Reload").shortcut("⌘R"))
            .submenu(
                Submenu::new("More Tools")
                    .width(px(176.0))
                    .item(MenuItem::new("Save Page..."))
                    .item(MenuItem::new("Create Shortcut..."))
                    .item(MenuItem::new("Name Window..."))
                    .separator()
                    .item(MenuItem::new("Developer Tools"))
                    .separator()
                    .item(MenuItem::new("Delete").destructive(true)),
            )
            .separator()
            .item(MenuItem::new("Show Bookmarks").checked(self.bookmarks).on_select(cx.listener(
                |this, _: &ClickEvent, _, cx| {
                    this.bookmarks = !this.bookmarks;
                    cx.notify();
                },
            )))
            .item(MenuItem::new("Show Full URLs").checked(self.full_urls).on_select(cx.listener(
                |this, _: &ClickEvent, _, cx| {
                    this.full_urls = !this.full_urls;
                    cx.notify();
                },
            )))
            .separator()
            .label("People");
        for (ix, name) in PEOPLE.into_iter().enumerate() {
            menu = menu.item(MenuItem::new(name).radio(self.person == ix).on_select(cx.listener(
                move |this, _: &ClickEvent, _, cx| {
                    this.person = ix;
                    cx.notify();
                },
            )));
        }
        menu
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
