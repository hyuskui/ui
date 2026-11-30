//! With Text
//!
//! Children can mix an icon and a label; the toggle grows to fit them.
//! @order 2

use gpui::{prelude::*, px, svg, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::toggle::Toggle;
use crate::icons::ITALIC;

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
