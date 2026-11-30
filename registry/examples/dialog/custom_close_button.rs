//! Custom Close Button
//!
//! Pass a button of your own in `footer` and close the dialog from its click handler.
//! @order 1

use gpui::{div, prelude::*, px, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dialog::Dialog;

#[derive(Default)]
pub struct DialogCustomClose {
    open: bool,
}

impl Render for DialogCustomClose {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        Dialog::new("dialog-custom-close", self.open)
            .trigger(Button::new("dialog-custom-close-trigger", "Share").variant(ButtonVariant::Outline))
            .title("Share link")
            .description("Anyone who has this link will be able to view this.")
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .child(
                div()
                    .h(px(36.0))
                    .px_3()
                    .flex()
                    .items_center()
                    .rounded(theme.radius)
                    .border_1()
                    .border_color(theme.input)
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child("https://hyuskui.com/docs/installation"),
            )
            .footer(
                Button::new("dialog-custom-close-button", "Close")
                    .variant(ButtonVariant::Secondary)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open = false;
                        cx.notify();
                    })),
            )
    }
}
