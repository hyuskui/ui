//! Swipe Handle
//!
//! Use `show_swipe_handle(true)` to show a grab bar on the drawer's inner edge.
//! @order 2
//! @height 288

use gpui::{div, prelude::*, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::drawer::{Drawer, DrawerSide, DrawerStyle};

#[derive(Default)]
pub struct DrawerSwipeHandle {
    open: bool,
}

impl Render for DrawerSwipeHandle {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        Drawer::new("drawer-swipe-handle", self.open)
            .style(DrawerStyle::Rhea)
            .side(DrawerSide::Bottom)
            .show_swipe_handle(true)
            .trigger(Button::new("drawer-swipe-handle-trigger", "Open Drawer").variant(ButtonVariant::Secondary))
            .title("Drawer")
            .description("Drawer with a swipe handle.")
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .child(div().w_full().h(gpui::px(320.0)).rounded(theme.radius_2xl()).bg(theme.muted))
            .footer(Button::new("drawer-swipe-handle-close", "Close").rounded_full().on_click(cx.listener(|this, _, _, cx| {
                this.open = false;
                cx.notify();
            })))
    }
}
