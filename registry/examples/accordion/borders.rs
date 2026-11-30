//! Borders
//!
//! Wrap the accordion in a bordered, rounded container and pad it to frame the items.
//! @order 3

use gpui::{div, prelude::*, px, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::accordion::Accordion;

#[derive(Default)]
pub struct AccordionBorders {
    open: Option<usize>,
}

impl Render for AccordionBorders {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .w(px(420.0))
            .px_4()
            .rounded(theme.radius)
            .border_1()
            .border_color(theme.border)
            .child(
                Accordion::new("accordion-borders")
                    .item("What is GPUI?", "The GPU-accelerated UI framework behind the Zed editor.")
                    .item("Does it run on the web?", "Yes. These previews are GPUI compiled to WebAssembly.")
                    .item("Which platforms?", "macOS, Linux, Windows and the browser.")
                    .open(self.open)
                    .on_toggle(cx.listener(|this, ix: &usize, _, cx| {
                        this.open = if this.open == Some(*ix) { None } else { Some(*ix) };
                        cx.notify();
                    })),
            )
    }
}
