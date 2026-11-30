use gpui::{div, prelude::*, px, Context, SharedString, Window};

use crate::ui::combobox::Combobox;

#[derive(Default)]
pub struct FrameworkPicker {
    framework: Option<SharedString>,
    open: bool,
}

impl Render for FrameworkPicker {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Top-aligned so the list has room to open downward in the preview.
        div().h(px(300.0)).child(
            Combobox::new("framework", self.framework.clone(), self.open)
                .placeholder("Select framework...")
                .search_placeholder("Search framework...")
                .empty("No framework found.")
                .option("next.js", "Next.js")
                .option("sveltekit", "SvelteKit")
                .option("nuxt.js", "Nuxt.js")
                .option("remix", "Remix")
                .option("astro", "Astro")
                .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                    this.framework = Some(value.clone());
                    cx.notify();
                }))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                })),
        )
    }
}
