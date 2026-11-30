//! Group
//!
//! A list of checkboxes under a `FieldSet` legend, backed by one array in the view.
//! @order 4

use gpui::{prelude::*, Context, Window};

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
        let mut group = FieldSet::new()
            .legend("Show these items on the desktop:")
            .description("Select the items you want to show on the desktop.");
        for (ix, label) in ITEMS.into_iter().enumerate() {
            group = group.child(
                Checkbox::new(("checkbox-group", ix), self.checked[ix])
                    .label(label)
                    .on_toggle(cx.listener(move |this, checked: &bool, _, cx| {
                        this.checked[ix] = *checked;
                        cx.notify();
                    })),
            );
        }
        group
    }
}
