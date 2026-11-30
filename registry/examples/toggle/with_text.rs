//! With Text
//!
//! Children can mix an icon and a label; the toggle grows to fit them.
//! @order 2

use gpui::{prelude::*, px, svg, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::toggle::Toggle;

const ITALIC: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="19" x2="10" y1="4" y2="4"/><line x1="14" x2="5" y1="20" y2="20"/><line x1="15" x2="9" y1="4" y2="20"/></svg>"#;

#[derive(Default)]
pub struct ToggleWithText {
    italic: bool,
}

impl Render for ToggleWithText {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let fg = cx.theme().foreground;
        Toggle::new("with-text-italic", self.italic)
            .child(svg().data(ITALIC).size(px(16.0)).text_color(fg))
            .child("Italic")
            .on_toggle(cx.listener(|this, pressed: &bool, _, cx| {
                this.italic = *pressed;
                cx.notify();
            }))
    }
}
