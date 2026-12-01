//! Position
//!
//! Use `side` to set the edge the drawer slides in from: `Top`, `Bottom` (the default), `Left` or `Right`.
//! @order 1
//! @height 288

use gpui::{div, prelude::*, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::drawer::{Drawer, DrawerSide, DrawerStyle};

#[derive(Default)]
pub struct DrawerPosition {
    open: bool,
}

impl Render for DrawerPosition {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        Drawer::new("drawer-position", self.open)
            .style(DrawerStyle::Rhea)
            .side(DrawerSide::Left)
            .trigger(Button::new("drawer-position-trigger", "Open Left Drawer").variant(ButtonVariant::Secondary))
            .title("Move Goal")
            .description("Set your daily activity goal.")
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .child(div().size_full().rounded(theme.radius_2xl()).bg(theme.muted))
            .footer(Button::new("drawer-position-close", "Close").rounded_full().on_click(cx.listener(|this, _, _, cx| {
                this.open = false;
                cx.notify();
            })))
    }
}
