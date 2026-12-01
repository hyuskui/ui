//! Checkboxes
//!
//! `checked` turns an item into a checkbox. The menu stays open so several can be toggled.
//! @order 6
//! @height 288

use gpui::{div, prelude::*, px, App, ClickEvent, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::context_menu::ContextMenu;
use crate::ui::dropdown_menu::MenuItem;

const OPTIONS: [&str; 3] = ["Show Bookmarks Bar", "Show Full URLs", "Show Developer Tools"];

pub struct ContextMenuCheckboxes {
    open: bool,
    checked: [bool; 3],
}

// The bookmarks bar and developer tools start shown, so `Default` is written out.
impl Default for ContextMenuCheckboxes {
    fn default() -> Self {
        Self {
            open: false,
            checked: [true, false, true],
        }
    }
}

impl Render for ContextMenuCheckboxes {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut menu = ContextMenu::new("context-menu-checkboxes", self.open)
            .trigger(area(cx))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }));
        for (ix, option) in OPTIONS.into_iter().enumerate() {
            menu = menu.item(MenuItem::new(option).checked(self.checked[ix]).on_select(cx.listener(
                move |this, _: &ClickEvent, _, cx| {
                    this.checked[ix] = !this.checked[ix];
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
