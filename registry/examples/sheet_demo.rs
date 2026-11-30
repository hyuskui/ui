use gpui::{div, prelude::*, Context, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::sheet::{Sheet, SheetSide};
use crate::ui::switch::Switch;

#[derive(Default)]
pub struct NotificationsView {
    /// The side the sheet is open on, or `None` when closed.
    open_on: Option<SheetSide>,
    mentions: bool,
    digest: bool,
}

impl Render for NotificationsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sides = [
            ("Top", SheetSide::Top),
            ("Right", SheetSide::Right),
            ("Bottom", SheetSide::Bottom),
            ("Left", SheetSide::Left),
        ];

        div()
            .flex()
            .gap_2()
            .children(sides.into_iter().map(|(label, side)| {
                Button::new(label, label)
                    .variant(ButtonVariant::Outline)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_on = Some(side);
                        cx.notify();
                    }))
            }))
            .child(
                Sheet::new("notifications", self.open_on.is_some())
                    .side(self.open_on.unwrap_or_default())
                    .title("Notifications")
                    .description("Choose what we email you about.")
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        if !open {
                            this.open_on = None;
                        }
                        cx.notify();
                    }))
                    .child(
                        Switch::new("mentions", self.mentions)
                            .label("Mentions and replies")
                            .on_toggle(cx.listener(|this, on: &bool, _, cx| {
                                this.mentions = *on;
                                cx.notify();
                            })),
                    )
                    .child(
                        Switch::new("digest", self.digest)
                            .label("Weekly digest")
                            .on_toggle(cx.listener(|this, on: &bool, _, cx| {
                                this.digest = *on;
                                cx.notify();
                            })),
                    )
                    .footer(Button::new("save", "Save changes").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.open_on = None;
                            cx.notify();
                        },
                    ))),
            )
    }
}
