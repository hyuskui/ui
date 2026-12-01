//! Shortcuts
//!
//! `shortcut` adds a right-aligned hint. It is display only: bind the keys in your app.
//! @order 2
//! @height 288

use gpui::{prelude::*, Context, Window};

use crate::icons::{CREDIT_CARD, SETTINGS, USER};
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::command::{Command, CommandDialog, CommandGroup, CommandItem};

#[derive(Default)]
pub struct CommandShortcuts {
    open: bool,
}

impl Render for CommandShortcuts {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let command = Command::new("commandshortcuts-command")
            .placeholder("Type a command or search...")
            .group(
                CommandGroup::new("Settings")
                    .item(CommandItem::new("Profile").icon(USER).shortcut("⌘P"))
                    .item(CommandItem::new("Billing").icon(CREDIT_CARD).shortcut("⌘B"))
                    .item(CommandItem::new("Settings").icon(SETTINGS).shortcut("⌘S")),
            );
        CommandDialog::new("commandshortcuts", self.open, command)
            .trigger(Button::new("open-menu", "Open Menu").variant(ButtonVariant::Outline))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
    }
}
