//! Basic
//!
//! A popover with a title and a description. Click the trigger again, click outside or press
//! Escape to close it.
//! @order 1

use gpui::{div, prelude::*, Context, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::popover::Popover;

#[derive(Default)]
pub struct PopoverBasic {
    open: bool,
}

impl Render for PopoverBasic {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        Popover::new("popover-basic", self.open)
            .trigger(Button::new("popover-basic-trigger", "Open Popover").variant(ButtonVariant::Outline))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().font_weight(FontWeight::MEDIUM).child("Dimensions"))
                    .child(div().text_color(theme.muted_foreground).child("Set the dimensions for the layer.")),
            )
    }
}
