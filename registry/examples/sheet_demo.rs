use gpui::{div, prelude::*, Context, Focusable, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::input::TextInput;
use crate::ui::label::Label;
use crate::ui::sheet::Sheet;

#[derive(Default)]
pub struct SheetDemo {
    open: bool,
}

impl Render for SheetDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let name = window.use_keyed_state("sheet-demo-name", cx, |_, cx| {
            TextInput::new(cx).default_value("Pedro Duarte")
        });
        let username = window.use_keyed_state("sheet-demo-username", cx, |_, cx| {
            TextInput::new(cx).default_value("@peduarte")
        });
        let first = name.read(cx).focus_handle(cx);
        let field = |label: &'static str, input| div().flex().flex_col().gap_3().child(Label::new(label)).child(input);
        let close = |this: &mut Self, _: &gpui::ClickEvent, _: &mut Window, cx: &mut Context<Self>| {
            this.open = false;
            cx.notify();
        };

        Sheet::new("sheet-demo", self.open)
            .trigger(Button::new("sheet-demo-trigger", "Open").variant(ButtonVariant::Outline))
            .initial_focus(first)
            .title("Edit profile")
            .description("Make changes to your profile here. Click save when you're done.")
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .child(div().flex().flex_col().gap_6().child(field("Name", name)).child(field("Username", username)))
            .footer(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(Button::new("sheet-demo-save", "Save changes").on_click(cx.listener(close)))
                    .child(
                        Button::new("sheet-demo-close", "Close")
                            .variant(ButtonVariant::Outline)
                            .on_click(cx.listener(close)),
                    ),
            )
    }
}
