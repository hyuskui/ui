//! Non Modal
//!
//! `modal(false)` drops the backdrop so the page stays usable while the drawer is open, and
//! `close_on_outside_click(false)` keeps it open while you click around.
//! @order 4
//! @height 288

use gpui::{div, prelude::*, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::drawer::{Drawer, DrawerSide, DrawerStyle};

#[derive(Default)]
pub struct DrawerNonModal {
    open: bool,
}

impl Render for DrawerNonModal {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        Drawer::new("drawer-non-modal", self.open)
            .style(DrawerStyle::Rhea)
            .side(DrawerSide::Right)
            .modal(false)
            .close_on_outside_click(false)
            .trigger(Button::new("drawer-non-modal-trigger", "Non Modal").variant(ButtonVariant::Outline))
            .title("Non Modal Drawer")
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .child(div().size_full().rounded(theme.radius_2xl()).bg(theme.muted))
            .footer(Button::new("drawer-non-modal-close", "Close").rounded_full().on_click(cx.listener(|this, _, _, cx| {
                this.open = false;
                cx.notify();
            })))
    }
}
