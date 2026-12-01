//! Basic
//!
//! Type to filter the list, or open it with the chevron or the arrow keys.
//! @order 1
//! @height 288

use gpui::{prelude::*, Context, SharedString, Window};

use crate::ui::combobox::Combobox;

const FRAMEWORKS: [&str; 5] = ["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"];

#[derive(Default)]
pub struct ComboboxBasic {
    value: Option<SharedString>,
    open: bool,
}

impl Render for ComboboxBasic {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Combobox::new("comboboxbasic", self.value.clone(), self.open)
            .placeholder("Select a framework")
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
