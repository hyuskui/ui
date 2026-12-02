//! Button
//!
//! The four SwiftUI styles in three sizes, a destructive button, and a full-width action at the
//! bottom of the screen.
//! @order 8

use gpui::{div, prelude::*, px, Context, Window};

use crate::icons::{PLUS, SEND, TRASH_2};
use crate::ios::button::{Button, ButtonSize, ButtonStyle};
use crate::ios::kit::{safe_area, text};
use crate::theme::ActiveTheme;

#[derive(Default)]
pub struct Buttons {
    taps: usize,
}

impl Render for Buttons {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let safe = safe_area(window, cx);
        let row = |label: &'static str, style: ButtonStyle| {
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(div().w(px(64.0)).text_size(px(text::FOOTNOTE)).text_color(theme.muted_foreground).child(label))
                .child(Button::new((label, 0usize), "Small").style(style).size(ButtonSize::Small).on_click(|_, _, _| {}))
                .child(Button::new((label, 1usize), "Medium").style(style).on_click(|_, _, _| {}))
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.background)
            .text_color(theme.foreground)
            .pt(safe.top + px(16.0))
            .pb(safe.bottom + px(16.0))
            .px(px(16.0))
            .gap(px(16.0))
            .child(row("Filled", ButtonStyle::Filled))
            .child(row("Tinted", ButtonStyle::Tinted))
            .child(row("Gray", ButtonStyle::Gray))
            .child(row("Plain", ButtonStyle::Plain))
            .child(
                div()
                    .flex()
                    .gap(px(10.0))
                    .child(Button::new("add", "Add").icon(PLUS).style(ButtonStyle::Tinted).on_click(|_, _, _| {}))
                    .child(
                        Button::new("delete", "Delete")
                            .icon(TRASH_2)
                            .style(ButtonStyle::Tinted)
                            .destructive(true)
                            .on_click(|_, _, _| {}),
                    )
                    .child(Button::new("disabled", "Disabled").style(ButtonStyle::Gray).disabled(true)),
            )
            .child(div().flex_1())
            .child(
                div()
                    .text_center()
                    .text_size(px(text::FOOTNOTE))
                    .text_color(theme.muted_foreground)
                    .child(format!("Sent {} times", self.taps)),
            )
            .child(
                Button::new("send", "Send Message")
                    .icon(SEND)
                    .size(ButtonSize::Large)
                    .full_width(true)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.taps += 1;
                        cx.notify();
                    })),
            )
    }
}
