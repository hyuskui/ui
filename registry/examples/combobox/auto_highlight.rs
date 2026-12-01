//! Auto Highlight
//!
//! `auto_highlight(true)` highlights the first match as you type, so Enter picks it.
//! @order 8
//! @height 288

use gpui::{prelude::*, Context, SharedString, Window};

use crate::ui::combobox::Combobox;

const FRAMEWORKS: [&str; 5] = ["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"];

#[derive(Default)]
pub struct ComboboxAutoHighlight {
    value: Option<SharedString>,
    open: bool,
}

impl Render for ComboboxAutoHighlight {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Combobox::new("comboboxautohighlight", self.value.clone(), self.open)
            .placeholder("Select a framework")
            .auto_highlight(true)
            .map(|this| FRAMEWORKS.into_iter().fold(this, |this, name| this.option(name, name)))
            .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                this.value = (!value.is_empty()).then(|| value.clone());
                cx.notify();
            }))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
    }
}
