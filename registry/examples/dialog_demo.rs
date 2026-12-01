use gpui::{div, prelude::*, Context, Focusable, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dialog::Dialog;
use crate::ui::input::TextInput;
use crate::ui::label::Label;

#[derive(Default)]
pub struct DialogDemo {
    open: bool,
}

impl Render for DialogDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let name = window.use_keyed_state("dialog-demo-name", cx, |_, cx| {
            TextInput::new(cx).default_value("Pedro Duarte")
        });
        let username = window.use_keyed_state("dialog-demo-username", cx, |_, cx| {
            TextInput::new(cx).default_value("@peduarte")
        });
        let first = name.read(cx).focus_handle(cx);
        let field = |label: &'static str, input| div().flex().flex_col().gap_2().child(Label::new(label)).child(input);

        Dialog::new("dialog-demo", self.open)
            .trigger(Button::new("dialog-demo-trigger", "Open Dialog").variant(ButtonVariant::Outline))
            .initial_focus(first)
            .title("Edit profile")
            .description("Make changes to your profile here. Click save when you're done.")
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .child(div().flex().flex_col().gap_5().child(field("Name", name)).child(field("Username", username)))
            .footer(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        Button::new("dialog-demo-cancel", "Cancel")
                            .variant(ButtonVariant::Outline)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open = false;
                                cx.notify();
                            })),
                    )
                    .child(Button::new("dialog-demo-save", "Save changes").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.open = false;
                            cx.notify();
                        },
                    ))),
            )
    }
}
