//! With Form
//!
//! A popover can hold inputs. Each `TextInput` is an entity, kept across frames with
//! `use_keyed_state`, so its text survives the popover closing.
//! @order 3

use gpui::{div, prelude::*, px, Context, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::input::TextInput;
use crate::ui::label::Label;
use crate::ui::popover::Popover;

const FIELDS: [(&str, &str); 4] = [
    ("Width", "100%"),
    ("Max. width", "300px"),
    ("Height", "25px"),
    ("Max. height", "none"),
];

#[derive(Default)]
pub struct PopoverWithForm {
    open: bool,
}

impl Render for PopoverWithForm {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let inputs: Vec<_> = FIELDS
            .iter()
            .enumerate()
            .map(|(ix, (label, value))| {
                let input = window.use_keyed_state(("popover-form-input", ix), cx, |_, cx| {
                    TextInput::new(cx).default_value(*value)
                });
                div()
                    .flex()
                    .items_center()
                    .gap_4()
                    .child(div().w(px(88.0)).flex_none().child(Label::new(*label)))
                    .child(div().flex_1().child(input))
            })
            .collect();
        let theme = cx.theme();

        Popover::new("popover-form", self.open)
            .width(px(320.0))
            .trigger(Button::new("popover-form-trigger", "Open Popover").variant(ButtonVariant::Outline))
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
            .child(div().mt_4().flex().flex_col().gap_2().children(inputs))
    }
}
