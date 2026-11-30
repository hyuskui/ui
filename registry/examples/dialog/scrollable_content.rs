//! Scrollable Content
//!
//! Long content scrolls inside a container with a max height while the title stays in view.
//! @order 4

use gpui::{div, prelude::*, px, Context, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dialog::Dialog;

const RELEASES: [(&str, &str); 8] = [
    ("v1.8.0", "Adds a hover card, keyboard navigation for menus, and a compact density setting."),
    ("v1.7.2", "Fixes the input caret jumping when text is pasted into a selection."),
    ("v1.7.0", "Sheets slide in from any edge. Dialogs animate in with a short fade."),
    ("v1.6.1", "Tooltips no longer flicker when the pointer crosses the trigger's border."),
    ("v1.6.0", "New toggle group and button group components."),
    ("v1.5.0", "Dark theme tokens are tuned for contrast; borders are easier to see."),
    ("v1.4.0", "Adds popover alignment and window-edge collision handling."),
    ("v1.3.0", "First release of the command-line installer."),
];

#[derive(Default)]
pub struct DialogScrollableContent {
    open: bool,
}

impl Render for DialogScrollableContent {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        Dialog::new("dialog-scrollable", self.open)
            .trigger(Button::new("dialog-scrollable-trigger", "Scrollable Content").variant(ButtonVariant::Outline))
            .title("Changelog")
            .description("Everything that changed in recent releases.")
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .child(
                div()
                    .id("dialog-scrollable-body")
                    .max_h(px(280.0))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .text_sm()
                    .children(RELEASES.iter().map(|(version, notes)| {
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(div().font_weight(FontWeight::MEDIUM).child(*version))
                            .child(div().text_color(theme.muted_foreground).child(*notes))
                    })),
            )
    }
}
