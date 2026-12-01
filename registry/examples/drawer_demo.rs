use gpui::{prelude::*, px, Context, Window};

use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::drawer::{Drawer, DrawerSide, DrawerStyle};
use crate::ui::radio_group::RadioGroup;

const DELIVERY_TIMES: [(&str, &str); 5] = [
    ("Standard delivery", "25–35 min · Driver assigned now"),
    ("5:00 PM – 5:15 PM", "Prep starts at 4:45 PM"),
    ("5:30 PM – 5:45 PM", "Good if you're heading home"),
    ("6:00 PM – 6:15 PM", "Most popular · High demand"),
    ("6:30 PM – 6:45 PM", "Last slot before kitchen closes"),
];

#[derive(Default)]
pub struct DrawerDemo {
    open: bool,
    delivery_time: usize,
}

impl Render for DrawerDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let close = |this: &mut Self, _: &gpui::ClickEvent, _: &mut Window, cx: &mut Context<Self>| {
            this.open = false;
            cx.notify();
        };

        // shadcn's docs page shows the Rhea drawer, from the right on a desktop-sized window.
        Drawer::new("drawer-demo", self.open)
            .style(DrawerStyle::Rhea)
            .side(DrawerSide::Right)
            .trigger(Button::new("drawer-demo-trigger", "Open Drawer").variant(ButtonVariant::Secondary))
            .title("Pick a delivery time")
            .description("We'll prepare your order as soon as possible.")
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .child(
                DELIVERY_TIMES
                    .iter()
                    .fold(RadioGroup::new("drawer-demo-times", Some(self.delivery_time)).cards(true).rhea(true), |group, (label, description)| {
                        let group = group.option_with_description(*label, *description);
                        // shadcn badges the first slot as the fastest.
                        if *label == "Standard delivery" {
                            group.suffix(Badge::new("Fastest").variant(BadgeVariant::Secondary))
                        } else {
                            group
                        }
                    })
                    .on_change(cx.listener(|this, index: &usize, _, cx| {
                        this.delivery_time = *index;
                        cx.notify();
                    })),
            )
            .footer(
                gpui::div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(Button::new("drawer-demo-confirm", "Confirm Delivery Time")
                            .rounded_full()
                            // rhea buttons: 12px side padding, and this one is 34px tall.
                            .padding_x(px(12.0))
                            .height(px(34.0)).on_click(cx.listener(close)))
                    .child(
                        Button::new("drawer-demo-cancel", "Cancel")
                            .variant(ButtonVariant::Outline)
                            .rounded_full()
                            .padding_x(px(12.0))
                            .on_click(cx.listener(close)),
                    ),
            )
    }
}
