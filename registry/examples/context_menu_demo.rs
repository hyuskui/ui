use gpui::{div, prelude::*, px, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::context_menu::ContextMenu;
use crate::ui::dropdown_menu::MenuItem;

#[derive(Default)]
pub struct CanvasView {
    open: bool,
}

impl Render for CanvasView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let area = div()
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
            .child("Right click here");

        ContextMenu::new("canvas-menu", self.open)
            .trigger(area)
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .item(MenuItem::new("Back").shortcut("Alt+Left"))
            .item(MenuItem::new("Forward").shortcut("Alt+Right").disabled(true))
            .item(MenuItem::new("Reload").shortcut("Ctrl+R"))
            .separator()
            .label("Developer")
            .item(MenuItem::new("Inspect element").on_select(|_, _, _| println!("inspect")))
    }
}
