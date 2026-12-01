//! Basic
//!
//! A popover with a title and a description. Click the trigger again, click outside or press
//! Escape to close it.
//! @order 1
//! @height 288

use gpui::{prelude::*, Context, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::popover::{Align, Popover, PopoverDescription, PopoverHeader, PopoverTitle};

#[derive(Default)]
pub struct PopoverBasic {
    open: bool,
}

impl Render for PopoverBasic {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Popover::new("popover-basic", self.open)
            .align(Align::Start)
            .trigger(Button::new("popover-basic-trigger", "Open Popover").variant(ButtonVariant::Outline))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .child(
                PopoverHeader::new()
                    .child(PopoverTitle::new("Dimensions"))
                    .child(PopoverDescription::new("Set the dimensions for the layer.")),
            )
    }
}
