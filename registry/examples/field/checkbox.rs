//! Checkbox
//!
//! A `FieldSet` of checkboxes, then a single checkbox with a description.
//! @order 5

use gpui::{div, prelude::*, px, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::checkbox::Checkbox;
use crate::ui::field::FieldSet;

const ITEMS: [&str; 4] = ["Hard disks", "External disks", "CDs, DVDs, and iPods", "Connected servers"];

pub struct FieldCheckbox {
    shown: [bool; 4],
    sync: bool,
}

impl Default for FieldCheckbox {
    fn default() -> Self {
        Self {
            shown: [false, true, false, false],
            sync: true,
        }
    }
}

impl Render for FieldCheckbox {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut items = FieldSet::new()
            .legend("Show these items on the desktop")
            .description("Select the items you want to show on the desktop.");
        for (ix, label) in ITEMS.into_iter().enumerate() {
            items = items.child(
                Checkbox::new(("field-checkbox-item", ix), self.shown[ix])
                    .label(label)
                    .on_toggle(cx.listener(move |this, checked: &bool, _, cx| {
                        this.shown[ix] = *checked;
                        cx.notify();
                    })),
            );
        }

        div()
            .w(px(400.))
            .flex()
            .flex_col()
            .gap_6()
            .child(items)
            .child(div().h(px(1.)).bg(cx.theme().border))
            .child(
                Checkbox::new("field-checkbox-sync", self.sync)
                    .label("Sync Desktop & Documents folders")
                    .description(
                        "Your Desktop & Documents folders are being synced with iCloud Drive. \
                         You can access them from other devices.",
                    )
                    .on_toggle(cx.listener(|this, checked: &bool, _, cx| {
                        this.sync = *checked;
                        cx.notify();
                    })),
            )
    }
}
