//! Controlled State
//!
//! The view owns `open` and flips it in `on_open_change`, so anything else can read or set it too.
//! @order 1

use gpui::{div, prelude::*, px, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::collapsible::Collapsible;

#[derive(Default)]
pub struct CollapsibleControlled {
    open: bool,
}

impl Render for CollapsibleControlled {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .flex()
            .flex_col()
            .gap_3()
            .w(px(320.0))
            .child(
                div()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(if self.open { "State: open" } else { "State: closed" }),
            )
            .child(
                Collapsible::new("collapsible-controlled", self.open)
                    .trigger(Button::new("collapsible-controlled-trigger", "Toggle").variant(ButtonVariant::Outline))
                    .content(
                        div()
                            .mt_3()
                            .p_4()
                            .rounded(theme.radius)
                            .border_1()
                            .border_color(theme.border)
                            .text_sm()
                            .child("Content"),
                    )
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.open = *open;
                        cx.notify();
                    })),
            )
    }
}
