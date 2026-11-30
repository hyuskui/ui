//! Outline
//!
//! `ToggleVariant::Outline` adds a border and a light shadow, for toggles that sit on their own.
//! @order 1

use gpui::{div, prelude::*, px, svg, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::toggle::{Toggle, ToggleVariant};

const ITALIC: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="19" x2="10" y1="4" y2="4"/><line x1="14" x2="5" y1="20" y2="20"/><line x1="15" x2="9" y1="4" y2="20"/></svg>"#;
const BOLD: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 12h9a4 4 0 0 1 0 8H7a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h7a4 4 0 0 1 0 8"/></svg>"#;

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
                    .on_toggle(cx.listener(|this, pressed: &bool, _, cx| {
                        this.italic = *pressed;
                        cx.notify();
                    })),
            )
            .child(
                Toggle::new("outline-bold", self.bold)
                    .variant(ToggleVariant::Outline)
                    .child(svg().data(BOLD).size(px(16.0)).text_color(fg))
                    .on_toggle(cx.listener(|this, pressed: &bool, _, cx| {
                        this.bold = *pressed;
                        cx.notify();
                    })),
            )
    }
}
