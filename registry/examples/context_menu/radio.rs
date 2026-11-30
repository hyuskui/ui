//! Radio
//!
//! `radio` marks one option of a group with a dot. The view keeps which one is chosen.
//! @order 7

use gpui::{div, prelude::*, px, App, ClickEvent, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::context_menu::ContextMenu;
use crate::ui::dropdown_menu::MenuItem;

const PEOPLE: [&str; 3] = ["Pedro Duarte", "Colm Tuite", "Ada Lovelace"];

#[derive(Default)]
pub struct ContextMenuRadio {
    open: bool,
    person: usize,
}

impl Render for ContextMenuRadio {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let menu = ContextMenu::new("context-menu-radio", self.open)
            .trigger(area(cx))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .label("People")
            .separator();
        PEOPLE.iter().enumerate().fold(menu, |menu, (ix, name)| {
            menu.item(
                MenuItem::new(*name)
                    .radio(self.person == ix)
                    .on_select(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.person = ix;
                        cx.notify();
                    })),
            )
        })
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
