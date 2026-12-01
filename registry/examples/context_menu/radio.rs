//! Radio
//!
//! `radio` marks the chosen option of each group with a check. The view keeps which one it is.
//! @order 7
//! @height 288

use gpui::{div, prelude::*, px, App, ClickEvent, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::context_menu::ContextMenu;
use crate::ui::dropdown_menu::MenuItem;

const PEOPLE: [&str; 2] = ["Pedro Duarte", "Colm Tuite"];
const THEMES: [&str; 3] = ["Light", "Dark", "System"];

#[derive(Default)]
pub struct ContextMenuRadio {
    open: bool,
    person: usize,
    theme: usize,
}

impl Render for ContextMenuRadio {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut menu = ContextMenu::new("context-menu-radio", self.open)
            .trigger(area(cx))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .label("People");
        for (ix, name) in PEOPLE.into_iter().enumerate() {
            menu = menu.item(MenuItem::new(name).radio(self.person == ix).on_select(cx.listener(
                move |this, _: &ClickEvent, _, cx| {
                    this.person = ix;
                    cx.notify();
                },
            )));
        }
        menu = menu.separator().label("Theme");
        for (ix, theme) in THEMES.into_iter().enumerate() {
            menu = menu.item(MenuItem::new(theme).radio(self.theme == ix).on_select(cx.listener(
                move |this, _: &ClickEvent, _, cx| {
                    this.theme = ix;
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
