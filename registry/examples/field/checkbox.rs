//! Checkbox
//!
//! A `FieldSet` of checkboxes, then a single checkbox with a description.
//! @order 6

use gpui::{div, prelude::*, px, Context, FontWeight, Window};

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
            shown: [false; 4],
            sync: true,
        }
    }
}

impl Render for FieldCheckbox {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The inner `FieldGroup` is `gap-3`: 12px between the checkboxes.
        let mut list = div().flex().flex_col().gap_3();
        for (ix, label) in ITEMS.into_iter().enumerate() {
            list = list.child(
                Checkbox::new(("field-checkbox-item", ix), self.shown[ix])
                    .label(label)
                    .label_weight(FontWeight::NORMAL)
                    .on_toggle(cx.listener(move |this, checked: &bool, _, cx| {
                        this.shown[ix] = *checked;
                        cx.notify();
                    })),
            );
        }
        let items = FieldSet::new()
            .legend("Show these items on the desktop")
            .label_legend(true)
            .description("Select the items you want to show on the desktop.")
            .child(list);

        // `FieldGroup` (20px apart) with a `FieldSeparator`: a hairline in a 20px row pulled
        // 8px closer on each side.
        div()
            .w(px(320.))
            .flex()
            .flex_col()
            .gap_5()
            .child(items)
            .child(div().my(px(-8.)).h(px(20.)).flex().items_center().child(div().w_full().h(px(1.)).bg(cx.theme().border)))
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
