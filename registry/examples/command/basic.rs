//! Basic
//!
//! `CommandDialog` shows a command in a dialog a third of the way down the window.
//! @order 1
//! @height 288

use gpui::{prelude::*, Context, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::command::{Command, CommandDialog, CommandGroup, CommandItem};

#[derive(Default)]
pub struct CommandBasic {
    open: bool,
}

impl Render for CommandBasic {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let command = Command::new("commandbasic-command")
            .placeholder("Type a command or search...")
            .group(
                CommandGroup::new("Suggestions")
                    .item(CommandItem::new("Calendar"))
                    .item(CommandItem::new("Search Emoji"))
                    .item(CommandItem::new("Calculator")),
            );
        CommandDialog::new("commandbasic", self.open, command)
            .trigger(Button::new("open-menu", "Open Menu").variant(ButtonVariant::Outline))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
    }
}
