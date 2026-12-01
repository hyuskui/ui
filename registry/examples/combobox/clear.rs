//! Clear Button
//!
//! `show_clear(true)` puts an x in place of the chevron while there is a value.
//! @order 3
//! @height 288

use gpui::{prelude::*, Context, SharedString, Window};

use crate::ui::combobox::Combobox;

const FRAMEWORKS: [&str; 5] = ["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"];

pub struct ComboboxClear {
    value: Option<SharedString>,
    open: bool,
}

impl Default for ComboboxClear {
    fn default() -> Self {
        Self {
            value: Some("Next.js".into()),
            open: false,
        }
    }
}

impl Render for ComboboxClear {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Combobox::new("comboboxclear", self.value.clone(), self.open)
            .placeholder("Select a framework")
            .show_clear(true)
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
