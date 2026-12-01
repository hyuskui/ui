//! Scrollable
//!
//! A long list scrolls past 288px; the arrow keys keep the highlight in view.
//! @order 4
//! @height 288

use gpui::{prelude::*, Context, Window};

use crate::icons::{
    BELL, CALCULATOR, CALENDAR, CIRCLE_HELP, CLIPBOARD_PASTE, CODE, COPY, CREDIT_CARD, FILE_TEXT, FOLDER, FOLDER_PLUS,
    HOUSE, IMAGE, INBOX, LAYOUT_GRID, LIST, PLUS, SCISSORS, SETTINGS, TRASH, USER, ZOOM_IN, ZOOM_OUT,
};
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::command::{Command, CommandDialog, CommandGroup, CommandItem};

#[derive(Default)]
pub struct CommandScrollable {
    open: bool,
}

impl Render for CommandScrollable {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let command = Command::new("commandscrollable-command")
            .placeholder("Type a command or search...")
            .group(
                CommandGroup::new("Navigation")
                    .item(CommandItem::new("Home").icon(HOUSE).shortcut("⌘H"))
                    .item(CommandItem::new("Inbox").icon(INBOX).shortcut("⌘I"))
                    .item(CommandItem::new("Documents").icon(FILE_TEXT).shortcut("⌘D"))
                    .item(CommandItem::new("Folders").icon(FOLDER).shortcut("⌘F")),
            )
            .group(
                CommandGroup::new("Actions")
                    .item(CommandItem::new("New File").icon(PLUS).shortcut("⌘N"))
                    .item(CommandItem::new("New Folder").icon(FOLDER_PLUS).shortcut("⇧⌘N"))
                    .item(CommandItem::new("Copy").icon(COPY).shortcut("⌘C"))
                    .item(CommandItem::new("Cut").icon(SCISSORS).shortcut("⌘X"))
                    .item(CommandItem::new("Paste").icon(CLIPBOARD_PASTE).shortcut("⌘V"))
                    .item(CommandItem::new("Delete").icon(TRASH).shortcut("⌫")),
            )
            .group(
                CommandGroup::new("View")
                    .item(CommandItem::new("Grid View").icon(LAYOUT_GRID))
                    .item(CommandItem::new("List View").icon(LIST))
                    .item(CommandItem::new("Zoom In").icon(ZOOM_IN).shortcut("⌘+"))
                    .item(CommandItem::new("Zoom Out").icon(ZOOM_OUT).shortcut("⌘-")),
            )
            .group(
                CommandGroup::new("Account")
                    .item(CommandItem::new("Profile").icon(USER).shortcut("⌘P"))
                    .item(CommandItem::new("Billing").icon(CREDIT_CARD).shortcut("⌘B"))
                    .item(CommandItem::new("Settings").icon(SETTINGS).shortcut("⌘S"))
                    .item(CommandItem::new("Notifications").icon(BELL))
                    .item(CommandItem::new("Help & Support").icon(CIRCLE_HELP)),
            )
            .group(
                CommandGroup::new("Tools")
                    .item(CommandItem::new("Calculator").icon(CALCULATOR))
                    .item(CommandItem::new("Calendar").icon(CALENDAR))
                    .item(CommandItem::new("Image Editor").icon(IMAGE))
                    .item(CommandItem::new("Code Editor").icon(CODE)),
            );
        CommandDialog::new("commandscrollable", self.open, command)
            .trigger(Button::new("open-menu", "Open Menu").variant(ButtonVariant::Outline))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
    }
}
