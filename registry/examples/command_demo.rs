use gpui::prelude::*;
use gpui::{px, App, Window};

use crate::icons::{CALCULATOR, CALENDAR, CREDIT_CARD, SETTINGS, SMILE, USER};
use crate::ui::command::{Command, CommandGroup, CommandItem};

pub fn command_demo(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    gpui::div().w(px(384.0)).child(
        Command::new("command-demo")
            .bordered(true)
            .placeholder("Type a command or search...")
            .group(
                CommandGroup::new("Suggestions")
                    .item(CommandItem::new("Calendar").icon(CALENDAR))
                    .item(CommandItem::new("Search Emoji").icon(SMILE))
                    .item(CommandItem::new("Calculator").icon(CALCULATOR).disabled(true)),
            )
            .group(
                CommandGroup::new("Settings")
                    .item(CommandItem::new("Profile").icon(USER).shortcut("⌘P"))
                    .item(CommandItem::new("Billing").icon(CREDIT_CARD).shortcut("⌘B"))
                    .item(CommandItem::new("Settings").icon(SETTINGS).shortcut("⌘S")),
            ),
    )
}
