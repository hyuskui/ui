//! Destructive
//!
//! `destructive(true)` tints the action button red for an irreversible step, and
//! `media_destructive(true)` tints the media tile to match.
//! @order 5
//! @height 224

use gpui::{div, prelude::*, px, Context, HighlightStyle, StyledText, UnderlineStyle, Window};

use crate::icons::{icon, TRASH_2};
use crate::theme::ActiveTheme;
use crate::ui::alert_dialog::{AlertDialog, AlertDialogSize};
use crate::ui::button::{Button, ButtonVariant};

// shadcn's copy, missing "to" included.
const DESCRIPTION: &str =
    "This will permanently delete this chat conversation. View Settings delete any memories saved during this chat.";
/// "Settings", a link in shadcn's version.
const LINK: std::ops::Range<usize> = 58..66;

#[derive(Default)]
pub struct AlertDialogDestructive {
    open: bool,
}

impl Render for AlertDialogDestructive {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        AlertDialog::new("alert-dialog-destructive", self.open, "Delete chat?")
            .trigger(
                Button::new("alert-dialog-destructive-trigger", "Delete Chat").variant(ButtonVariant::Destructive),
            )
            .size(AlertDialogSize::Sm)
            .media(icon(TRASH_2).size(px(24.0)).text_color(theme.destructive))
            .media_destructive(true)
            .description_element(
                div().text_sm().line_height(px(20.0)).text_color(theme.muted_foreground).child(
                    StyledText::new(DESCRIPTION).with_highlights([(
                        LINK,
                        HighlightStyle {
                            underline: Some(UnderlineStyle { thickness: px(1.0), ..Default::default() }),
                            ..Default::default()
                        },
                    )]),
                ),
            )
            .action_label("Delete")
            .destructive(true)
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
    }
}

