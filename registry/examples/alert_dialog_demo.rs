use gpui::{prelude::*, Context, Window};

use crate::ui::alert_dialog::AlertDialog;
use crate::ui::button::{Button, ButtonVariant};

#[derive(Default)]
pub struct AlertDialogDemo {
    open: bool,
}

impl Render for AlertDialogDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        AlertDialog::new("alert-dialog-demo", self.open, "Are you absolutely sure?")
            .trigger(Button::new("alert-dialog-demo-trigger", "Show Dialog").variant(ButtonVariant::Outline))
            .description(
                "This action cannot be undone. This will permanently delete your account from our servers.",
            )
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
    }
}
