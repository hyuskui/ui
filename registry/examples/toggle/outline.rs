//! Outline
//!
//! `ToggleVariant::Outline` adds a border, for toggles that sit on their own.
//! @order 1

use gpui::{div, prelude::*, px, svg, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::toggle::{Toggle, ToggleVariant};
use crate::icons::{BOLD, ITALIC};

#[derive(Default)]
pub struct ToggleOutline {
    italic: bool,
    bold: bool,
}

impl Render for ToggleOutline {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let fg = cx.theme().foreground;
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                Toggle::new("outline-italic", self.italic)
                    .variant(ToggleVariant::Outline)
                    .child(svg().data(ITALIC).size(px(16.0)).text_color(fg))
                    .child("Italic")
                    .on_toggle(cx.listener(|this, pressed: &bool, _, cx| {
                        this.italic = *pressed;
                        cx.notify();
                    })),
            )
            .child(
                Toggle::new("outline-bold", self.bold)
                    .variant(ToggleVariant::Outline)
                    .child(svg().data(BOLD).size(px(16.0)).text_color(fg))
                    .child("Bold")
                    .on_toggle(cx.listener(|this, pressed: &bool, _, cx| {
                        this.bold = *pressed;
                        cx.notify();
                    })),
            )
    }
}
