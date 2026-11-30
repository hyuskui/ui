//! Nested
//!
//! A drawer can open another from its content. The parent stays mounted behind the front one and
//! ignores close requests until the nested drawer is gone.
//! @order 2

use gpui::{div, prelude::*, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::drawer::Drawer;

#[derive(Default)]
pub struct DrawerNested {
    open: bool,
    nested_open: bool,
}

impl Render for DrawerNested {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        let nested = Drawer::new("drawer-nested-inner", self.nested_open)
            .title("Notification settings")
            .description("Pick how often we email you.")
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.nested_open = *open;
                cx.notify();
            }))
            .child(
                div()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child("Close this drawer to return to your account settings."),
            )
            .footer(
                Button::new("drawer-nested-done", "Done").on_click(cx.listener(|this, _, _, cx| {
                    this.nested_open = false;
                    cx.notify();
                })),
            );

        Drawer::new("drawer-nested", self.open)
            .trigger(Button::new("drawer-nested-trigger", "Open Drawer").variant(ButtonVariant::Outline))
            .title("Account settings")
            .description("Manage your profile and preferences.")
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                // A click on the nested drawer lands outside this one; it shouldn't close both.
                if !*open && this.nested_open {
                    return;
                }
                this.open = *open;
                cx.notify();
            }))
            .child(
                div()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child("Notification preferences open in a second drawer on top of this one."),
            )
            .child(nested)
            .footer(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        Button::new("drawer-nested-close", "Close")
                            .variant(ButtonVariant::Outline)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open = false;
                                cx.notify();
                            })),
                    )
                    .child(Button::new("drawer-nested-open", "Notifications").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.nested_open = true;
                            cx.notify();
                        },
                    ))),
            )
    }
}
