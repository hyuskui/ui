//! Groups
//!
//! Each `CommandGroup` has a heading, with a separator between groups.
//! @order 3
//! @height 288

use gpui::{prelude::*, Context, Window};

use crate::icons::{CALCULATOR, CALENDAR, CREDIT_CARD, SETTINGS, SMILE, USER};
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::command::{Command, CommandDialog, CommandGroup, CommandItem};

#[derive(Default)]
pub struct CommandGroups {
    open: bool,
}

impl Render for CommandGroups {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let command = Command::new("commandgroups-command")
            .placeholder("Type a command or search...")
            .group(
                CommandGroup::new("Suggestions")
                    .item(CommandItem::new("Calendar").icon(CALENDAR))
                    .item(CommandItem::new("Search Emoji").icon(SMILE))
                    .item(CommandItem::new("Calculator").icon(CALCULATOR)),
            )
            .group(
                CommandGroup::new("Settings")
                    .item(CommandItem::new("Profile").icon(USER).shortcut("⌘P"))
                    .item(CommandItem::new("Billing").icon(CREDIT_CARD).shortcut("⌘B"))
                    .item(CommandItem::new("Settings").icon(SETTINGS).shortcut("⌘S")),
            );
        CommandDialog::new("commandgroups", self.open, command)
            .trigger(Button::new("open-menu", "Open Menu").variant(ButtonVariant::Outline))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
    }
}
