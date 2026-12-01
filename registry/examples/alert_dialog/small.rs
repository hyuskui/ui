//! Small
//!
//! `AlertDialogSize::Sm` makes a narrower dialog with centered text and buttons that split the
//! footer, for short yes-or-no questions.
//! @order 2
//! @height 224

use gpui::{prelude::*, Context, Window};

use crate::ui::alert_dialog::{AlertDialog, AlertDialogSize};
use crate::ui::button::{Button, ButtonVariant};

#[derive(Default)]
pub struct AlertDialogSmall {
    open: bool,
}

impl Render for AlertDialogSmall {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        AlertDialog::new("alert-dialog-small", self.open, "Allow accessory to connect?")
            .trigger(Button::new("alert-dialog-small-trigger", "Show Dialog").variant(ButtonVariant::Outline))
            .size(AlertDialogSize::Sm)
            .description("Do you want to allow the USB accessory to connect to this device?")
            .cancel_label("Don't allow")
            .action_label("Allow")
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
    }
}
