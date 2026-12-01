//! Snap Points
//!
//! `snap_points` gives a bottom drawer resting heights. It opens at the first; drag it to snap
//! between them, or down past the last to dismiss it.
//! @order 5
//! @height 288

use gpui::{div, prelude::*, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::drawer::{Drawer, DrawerSide, DrawerSnapPoint, DrawerStyle};

#[derive(Default)]
pub struct DrawerSnapPoints {
    open: bool,
}

impl Render for DrawerSnapPoints {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        Drawer::new("drawer-snap-points", self.open)
            .style(DrawerStyle::Rhea)
            .side(DrawerSide::Bottom)
            .show_swipe_handle(true)
            // shadcn's `["31rem", 1]`: a 31rem peek, then fully open.
            .snap_points([DrawerSnapPoint::Height(gpui::px(496.0)), DrawerSnapPoint::Fraction(1.0)])
            .trigger(Button::new("drawer-snap-points-trigger", "Open Snap Drawer").variant(ButtonVariant::Outline))
            .title("Snap points")
            .description("Drag the drawer to snap between a compact peek and a near full-height view.")
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .child(div().w_full().h(gpui::px(320.0)).rounded(theme.radius_2xl()).bg(theme.muted))
            .footer(Button::new("drawer-snap-points-close", "Close").rounded_full().on_click(cx.listener(|this, _, _, cx| {
                this.open = false;
                cx.notify();
            })))
    }
}
