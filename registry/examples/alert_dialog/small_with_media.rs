//! Small with Media
//!
//! With `AlertDialogSize::Sm` the media tile sits centered above the title.
//! @order 4
//! @height 224

use gpui::{prelude::*, px, Context, Window};

use crate::icons::{icon, BLUETOOTH};
use crate::theme::ActiveTheme;
use crate::ui::alert_dialog::{AlertDialog, AlertDialogSize};
use crate::ui::button::{Button, ButtonVariant};

#[derive(Default)]
pub struct AlertDialogSmallWithMedia {
    open: bool,
}

impl Render for AlertDialogSmallWithMedia {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        AlertDialog::new("alert-dialog-small-media", self.open, "Allow accessory to connect?")
            .trigger(
                Button::new("alert-dialog-small-media-trigger", "Show Dialog").variant(ButtonVariant::Outline),
            )
            .size(AlertDialogSize::Sm)
            .media(icon(BLUETOOTH).size(px(24.0)).text_color(cx.theme().foreground))
            .description("Do you want to allow the USB accessory to connect to this device?")
            .cancel_label("Don't allow")
            .action_label("Allow")
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
    }
}

