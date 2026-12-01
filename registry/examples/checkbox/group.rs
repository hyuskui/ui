//! Group
//!
//! A list of checkboxes under a `FieldSet` legend, backed by one array in the view.
//! @order 5

use gpui::{div, prelude::*, px, FontWeight, Context, Window};

use crate::ui::checkbox::Checkbox;
use crate::ui::field::FieldSet;

const ITEMS: [&str; 4] = ["Hard disks", "External disks", "CDs, DVDs, and iPods", "Connected servers"];

pub struct CheckboxGroup {
    checked: [bool; 4],
}

impl Default for CheckboxGroup {
    fn default() -> Self {
        Self { checked: [true, true, false, false] }
    }
}

impl Render for CheckboxGroup {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // shadcn's `FieldGroup className="gap-3"` with `font-normal` labels.
        let items = div().flex().flex_col().gap(px(12.)).children(ITEMS.into_iter().enumerate().map(|(ix, label)| {
            Checkbox::new(("checkbox-group", ix), self.checked[ix])
                .label(label)
                .label_weight(FontWeight::NORMAL)
                .on_toggle(cx.listener(move |this, checked: &bool, _, cx| {
                    this.checked[ix] = *checked;
                    cx.notify();
                }))
        }));
        FieldSet::new()
            .legend("Show these items on the desktop:")
            .label_legend(true)
            .description("Select the items you want to show on the desktop.")
            .child(items)
    }
}
