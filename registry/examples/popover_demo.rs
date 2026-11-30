use gpui::{div, prelude::*, px, Context, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::popover::Popover;

#[derive(Default)]
pub struct ShareView {
    open: bool,
}

impl Render for ShareView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        Popover::new("share", self.open)
            .trigger(Button::new("share-trigger", "Share").variant(ButtonVariant::Outline))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().font_weight(FontWeight::MEDIUM).child("Share document"))
                    .child(
                        div()
                            .text_color(theme.muted_foreground)
                            .child("Anyone with the link can view it."),
                    ),
            )
            .child(
                div()
                    .mt_4()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .h(px(32.0))
                            .px_3()
                            .flex()
                            .items_center()
                            .rounded(theme.radius)
                            .border_1()
                            .border_color(theme.input)
                            .text_color(theme.muted_foreground)
                            .child("hyuskui.com/d/x7k2"),
                    )
                    .child(
                        Button::new("copy-link", "Copy")
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open = false;
                                cx.notify();
                            })),
                    ),
            )
    }
}
