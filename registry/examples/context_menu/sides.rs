//! Sides
//!
//! `side` picks which side of the pointer the menu opens on.
//! @order 9
//! @height 288

use gpui::{div, prelude::*, px, App, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::context_menu::ContextMenu;
use crate::ui::dropdown_menu::MenuItem;
use crate::ui::popover::Side;

const SIDES: [(Side, &str); 4] = [
    (Side::Top, "top"),
    (Side::Right, "right"),
    (Side::Bottom, "bottom"),
    (Side::Left, "left"),
];

#[derive(Default)]
pub struct ContextMenuSides {
    open: Option<usize>,
}

impl Render for ContextMenuSides {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let menus = SIDES.into_iter().enumerate().map(|(ix, (side, name))| {
            ContextMenu::new(("context-menu-sides", ix), self.open == Some(ix))
                .side(side)
                .trigger(area(name, cx))
                .on_open_change(cx.listener(move |this, open: &bool, _, cx| {
                    this.open = open.then_some(ix);
                    cx.notify();
                }))
                .item(MenuItem::new("Back"))
                .item(MenuItem::new("Forward"))
                .item(MenuItem::new("Reload"))
        });
        // `grid w-full max-w-sm grid-cols-2 gap-4`.
        div().w(px(384.0)).flex().flex_wrap().gap(px(16.0)).children(menus)
    }
}

/// A half-width `aspect-video` drop area.
fn area(side: &str, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .w(px(184.0))
        .h(px(103.5))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme.radius_xl())
        .border_1()
        .border_dashed()
        .border_color(theme.border)
        .text_sm()
        .child(format!("Right click ({side})"))
}
