//! Media
//!
//! `media` puts an icon or image in a muted tile beside the title.
//! @order 3
//! @height 224

use gpui::{prelude::*, px, Context, Window};

use crate::icons::{icon, CIRCLE_FADING_PLUS};
use crate::theme::ActiveTheme;
use crate::ui::alert_dialog::AlertDialog;
use crate::ui::button::{Button, ButtonVariant};

#[derive(Default)]
pub struct AlertDialogMedia {
    open: bool,
}

impl Render for AlertDialogMedia {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        AlertDialog::new("alert-dialog-media", self.open, "Share this project?")
            .trigger(Button::new("alert-dialog-media-trigger", "Share Project").variant(ButtonVariant::Outline))
            .media(icon(CIRCLE_FADING_PLUS).size(px(24.0)).text_color(cx.theme().foreground))
            .description("Anyone with the link will be able to view and edit this project.")
            .action_label("Share")
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
    }
}

