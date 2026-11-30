use gpui::{div, prelude::*, px, App, Context, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::command::{Command, CommandDialog, CommandGroup, CommandItem};
use crate::icons::{CALCULATOR, CALENDAR, CREDIT_CARD, SETTINGS, SMILE, USER};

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
