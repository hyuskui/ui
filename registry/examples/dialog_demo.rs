use gpui::{div, prelude::*, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dialog::Dialog;

#[derive(Default)]
pub struct PublishView {
    open: bool,
}

impl Render for PublishView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let row = |label: &'static str, value: &'static str| {
            div()
                .flex()
                .justify_between()
                .text_sm()
                .child(div().text_color(theme.muted_foreground).child(label))
                .child(value)
        };

        Dialog::new("publish", self.open)
            .trigger(Button::new("publish-trigger", "Publish release").variant(ButtonVariant::Outline))
            .title("Publish v1.4.0")
            .description("The release becomes visible to everyone who installs it.")
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(row("Tag", "v1.4.0"))
                    .child(row("Commit", "6195b1a")),
            )
            .footer(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        Button::new("publish-cancel", "Cancel")
                            .variant(ButtonVariant::Outline)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open = false;
                                cx.notify();
                            })),
                    )
                    .child(Button::new("publish-confirm", "Publish").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.open = false;
                            cx.notify();
                        },
                    ))),
            )
    }
}
