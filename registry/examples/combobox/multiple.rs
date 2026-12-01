//! Multiple
//!
//! `multiple(values)` shows each chosen value as a chip; picking an option adds or removes it.
//! @order 2
//! @height 288

use gpui::{prelude::*, Context, SharedString, Window};

use crate::ui::combobox::Combobox;

const FRAMEWORKS: [&str; 5] = ["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"];

pub struct ComboboxMultiple {
    values: Vec<SharedString>,
    open: bool,
}

impl Default for ComboboxMultiple {
    fn default() -> Self {
        Self {
            values: vec![FRAMEWORKS[0].into()],
            open: false,
        }
    }
}

impl Render for ComboboxMultiple {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Combobox::new("combobox-multiple", None, self.open)
            .multiple(self.values.clone())
            .auto_highlight(true)
            .map(|this| FRAMEWORKS.into_iter().fold(this, |this, name| this.option(name, name)))
            .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                match this.values.iter().position(|v| v == value) {
                    Some(ix) => {
                        this.values.remove(ix);
                    }
                    None => this.values.push(value.clone()),
                }
                cx.notify();
            }))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
    }
}
