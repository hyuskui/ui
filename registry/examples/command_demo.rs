use gpui::{div, prelude::*, px, App, Context, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::command::{Command, CommandDialog, CommandGroup, CommandItem};

// Lucide icons, 24x24.
const CALENDAR: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M8 2v4"/><path d="M16 2v4"/><rect width="18" height="18" x="3" y="4" rx="2"/><path d="M3 10h18"/></svg>"#;
const SMILE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M8 14s1.5 2 4 2 4-2 4-2"/><line x1="9" x2="9.01" y1="9" y2="9"/><line x1="15" x2="15.01" y1="9" y2="9"/></svg>"#;
const CALCULATOR: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="16" height="20" x="4" y="2" rx="2"/><line x1="8" x2="16" y1="6" y2="6"/><line x1="16" x2="16" y1="14" y2="18"/><path d="M16 10h.01"/><path d="M12 10h.01"/><path d="M8 10h.01"/><path d="M12 14h.01"/><path d="M8 14h.01"/><path d="M12 18h.01"/><path d="M8 18h.01"/></svg>"#;
const USER: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2"/><circle cx="12" cy="7" r="4"/></svg>"#;
const CREDIT_CARD: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="20" height="14" x="2" y="5" rx="2"/><line x1="2" x2="22" y1="10" y2="10"/></svg>"#;
const SETTINGS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"/><circle cx="12" cy="12" r="3"/></svg>"#;

#[derive(Default)]
pub struct CommandDemo {
    dialog_open: bool,
    last_run: Option<SharedString>,
}

impl CommandDemo {
    fn run(cx: &mut Context<Self>) -> impl Fn(&SharedString, &mut Window, &mut App) + 'static {
        cx.listener(|this, value: &SharedString, _, cx| {
            this.last_run = Some(value.clone());
            this.dialog_open = false;
            cx.notify();
        })
    }

    /// Builds the same list for the inline palette and the dialog; each needs its own id.
    fn palette(&self, id: &'static str, cx: &mut Context<Self>) -> Command {
        Command::new(id)
            .group(
                CommandGroup::new("Suggestions")
                    .item(CommandItem::new("Calendar").icon(CALENDAR).on_select(Self::run(cx)))
                    .item(
                        CommandItem::new("Search Emoji")
                            .icon(SMILE)
                            .keywords(["smiley", "reaction"])
                            .on_select(Self::run(cx)),
                    )
                    .item(CommandItem::new("Calculator").icon(CALCULATOR).disabled(true)),
            )
            .group(
                CommandGroup::new("Settings")
                    .item(CommandItem::new("Profile").icon(USER).shortcut("Ctrl+P").on_select(Self::run(cx)))
                    .item(
                        CommandItem::new("Billing")
                            .icon(CREDIT_CARD)
                            .shortcut("Ctrl+B")
                            .on_select(Self::run(cx)),
                    )
                    .item(
                        CommandItem::new("Settings")
                            .icon(SETTINGS)
                            .shortcut("Ctrl+S")
                            .keywords(["preferences"])
                            .on_select(Self::run(cx)),
                    ),
            )
    }
}

impl Render for CommandDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (border, muted_fg, background, radius) =
            (theme.border, theme.muted_foreground, theme.background, theme.radius);
        let status: SharedString = match &self.last_run {
            Some(value) => format!("Ran \"{value}\"").into(),
            None => "Use the mouse, or Up, Down and Enter.".into(),
        };

        // A fixed height with the palette last keeps the button still while the list filters.
        div()
            .w(px(450.0))
            .h(px(300.0))
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(div().flex_1().truncate().text_sm().text_color(muted_fg).child(status))
                    .child(
                        CommandDialog::new("command-dialog", self.dialog_open, self.palette("command-in-dialog", cx))
                            .trigger(
                                Button::new("command-dialog-trigger", "Open as dialog")
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm),
                            )
                            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                this.dialog_open = *open;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .rounded(radius)
                    .border_1()
                    .border_color(border)
                    .bg(background)
                    .shadow_md()
                    .child(self.palette("command-inline", cx).max_height(px(212.0))),
            )
    }
}
