//! Alert
//!
//! A two-button alert with Cancel and a destructive Delete, and a three-button one where the
//! buttons stack.
//! @order 10

use gpui::{div, prelude::*, px, Context, Window};

use crate::ios::alert::{Alert, AlertRole};
use crate::ios::button::{Button, ButtonStyle};
use crate::ios::kit::text;
use crate::theme::ActiveTheme;

#[derive(Default)]
pub struct Alerts {
    delete_open: bool,
    save_open: bool,
    last: Option<&'static str>,
}

impl Alerts {
    fn finish(&mut self, choice: &'static str, cx: &mut Context<Self>) {
        self.last = Some(choice);
        cx.notify();
    }
}

impl Render for Alerts {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let this = cx.entity().downgrade();
        let pick = |choice: &'static str| {
            let this = this.clone();
            move |_: &mut Window, cx: &mut gpui::App| {
                this.update(cx, |this, cx| this.finish(choice, cx)).ok();
            }
        };
        let close = |which: fn(&mut Alerts)| {
            let this = this.clone();
            move |_: &mut Window, cx: &mut gpui::App| {
                this.update(cx, |this, cx| {
                    which(this);
                    cx.notify();
                })
                .ok();
            }
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(12.0))
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                Button::new("show-delete", "Delete Photo").style(ButtonStyle::Tinted).destructive(true).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.delete_open = true;
                        cx.notify();
                    }),
                ),
            )
            .child(Button::new("show-save", "Close Draft").style(ButtonStyle::Gray).on_click(cx.listener(
                |this, _, _, cx| {
                    this.save_open = true;
                    cx.notify();
                },
            )))
            .child(
                div()
                    .h(px(20.0))
                    .text_size(px(text::FOOTNOTE))
                    .text_color(theme.muted_foreground)
                    .children(self.last.map(|last| format!("Chose: {last}"))),
            )
            .child(
                Alert::new("delete-alert", self.delete_open, "Delete this photo?")
                    .message("It will be removed from all your devices.")
                    .cancel("Cancel")
                    .button("Delete", AlertRole::Destructive, pick("Delete"))
                    .on_dismiss(close(|this| this.delete_open = false)),
            )
            .child(
                Alert::new("save-alert", self.save_open, "Save this draft?")
                    .message("You can finish it later from Drafts.")
                    .button("Save Draft", AlertRole::Default, pick("Save Draft"))
                    .button("Delete Draft", AlertRole::Destructive, pick("Delete Draft"))
                    .cancel("Cancel")
                    .on_dismiss(close(|this| this.save_open = false)),
            )
    }
}
