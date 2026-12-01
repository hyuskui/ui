//! With Form
//!
//! A popover with form fields inside. Each `TextInput` is an entity, kept across frames with
//! `use_keyed_state`, so its text survives the popover closing.
//! @order 3
//! @height 288

use gpui::{div, prelude::*, px, Context, Focusable, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::input::TextInput;
use crate::ui::label::Label;
use crate::ui::popover::{Align, Popover, PopoverDescription, PopoverHeader, PopoverTitle};

const FIELDS: [(&str, &str); 2] = [("Width", "100%"), ("Height", "25px")];

#[derive(Default)]
pub struct PopoverWithForm {
    open: bool,
}

impl Render for PopoverWithForm {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let fields: Vec<_> = FIELDS
            .iter()
            .enumerate()
            .map(|(ix, (label, value))| {
                let input = window.use_keyed_state(("popover-form-input", ix), cx, |_, cx| {
                    TextInput::new(cx).default_value(*value)
                });
                // A horizontal field. shadcn asks for a `w-1/2` label, which the input's
                // `w-full` squeezes down to this.
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().w(px(73.2)).flex_none().child(Label::new(*label)))
                    .child(div().flex_1().min_w_0().child(input))
            })
            .collect();
        // Opening focuses the first field, as Base UI focuses the first tabbable element.
        let first = window
            .use_keyed_state(("popover-form-input", 0usize), cx, |_, cx| TextInput::new(cx))
            .read(cx)
            .focus_handle(cx);

        Popover::new("popover-form", self.open)
            .width(px(256.0))
            .align(Align::Start)
            .trigger(Button::new("popover-form-trigger", "Open Popover").variant(ButtonVariant::Outline))
            .initial_focus(first)
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .child(
                PopoverHeader::new()
                    .child(PopoverTitle::new("Dimensions"))
                    .child(PopoverDescription::new("Set the dimensions for the layer.")),
            )
            .child(div().flex().flex_col().gap_4().children(fields))
    }
}
