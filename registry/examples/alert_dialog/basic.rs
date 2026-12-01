//! Basic
//!
//! A title, a description, and Cancel and Continue buttons. Only those buttons or Escape close it.
//! @order 1
//! @height 224

use gpui::{prelude::*, Context, Window};

use crate::ui::alert_dialog::AlertDialog;
use crate::ui::button::{Button, ButtonVariant};

#[derive(Default)]
pub struct AlertDialogBasic {
    open: bool,
}

impl Render for AlertDialogBasic {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        AlertDialog::new("alert-dialog-basic", self.open, "Are you absolutely sure?")
            .trigger(Button::new("alert-dialog-basic-trigger", "Show Dialog").variant(ButtonVariant::Outline))
            .description(
                "This action cannot be undone. This will permanently delete your account and remove \
                 your data from our servers.",
            )
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
    }
}
