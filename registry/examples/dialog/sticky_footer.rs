//! Sticky Footer
//!
//! Put long content in a scroll container with a max height; the `footer` sits outside it, so the
//! actions stay in view while the content scrolls.
//! @order 3

use gpui::{div, prelude::*, px, Context, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dialog::Dialog;

const SECTIONS: [(&str, &str); 6] = [
    ("Accounts", "You are responsible for keeping your credentials safe and for everything that happens under your account."),
    ("Acceptable use", "Don't use the service to break the law, send spam, or interfere with other people's use of it."),
    ("Your content", "You keep ownership of what you upload. You grant us the rights needed to store and display it for you."),
    ("Billing", "Paid plans renew automatically each month. You can cancel at any time and keep access until the period ends."),
    ("Termination", "We may suspend accounts that break these terms. You can export your data for 30 days afterwards."),
    ("Changes", "We'll email you at least two weeks before any change to these terms takes effect."),
];

#[derive(Default)]
pub struct DialogStickyFooter {
    open: bool,
}

impl Render for DialogStickyFooter {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        Dialog::new("dialog-sticky-footer", self.open)
            .trigger(Button::new("dialog-sticky-footer-trigger", "Sticky Footer").variant(ButtonVariant::Outline))
            .title("Terms of Service")
            .description("Please read the terms before you continue.")
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .child(
                div()
                    .id("dialog-sticky-footer-body")
                    .max_h(px(240.0))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .text_sm()
                    .children(SECTIONS.iter().map(|(heading, body)| {
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(div().font_weight(FontWeight::MEDIUM).child(*heading))
                            .child(div().text_color(theme.muted_foreground).child(*body))
                    })),
            )
            .footer(
                Button::new("dialog-sticky-footer-close", "Close")
                    .variant(ButtonVariant::Outline)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open = false;
                        cx.notify();
                    })),
            )
    }
}
