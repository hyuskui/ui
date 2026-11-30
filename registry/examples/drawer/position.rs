//! Position
//!
//! `side` sets the window edge the drawer slides in from: `Top`, `Bottom` (the default), `Left`
//! or `Right`.
//! @order 1

use gpui::{div, prelude::*, Context, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::drawer::{Drawer, DrawerSide};

#[derive(Default)]
pub struct DrawerPosition {
    /// The side the drawer is open on, or `None` when closed.
    open_on: Option<DrawerSide>,
}

impl Render for DrawerPosition {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sides = [
            ("Top", DrawerSide::Top),
            ("Right", DrawerSide::Right),
            ("Bottom", DrawerSide::Bottom),
            ("Left", DrawerSide::Left),
        ];
        let label = sides
            .iter()
            .find(|(_, side)| Some(*side) == self.open_on)
            .map_or("", |(label, _)| *label)
            .to_lowercase();

        div()
            .flex()
            .gap_2()
            .children(sides.into_iter().map(|(label, side)| {
                Button::new(("drawer-position", side as usize), label)
                    .variant(ButtonVariant::Outline)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_on = Some(side);
                        cx.notify();
                    }))
            }))
            .child(
                Drawer::new("drawer-position", self.open_on.is_some())
                    .side(self.open_on.unwrap_or_default())
                    .title("Move goal")
                    .description(format!("This drawer slides in from the {label}."))
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        if !open {
                            this.open_on = None;
                        }
                        cx.notify();
                    }))
                    .footer(
                        Button::new("drawer-position-close", "Close")
                            .variant(ButtonVariant::Outline)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_on = None;
                                cx.notify();
                            })),
                    ),
            )
    }
}
