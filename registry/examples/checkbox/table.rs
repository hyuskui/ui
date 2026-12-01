//! Table
//!
//! A checkbox column for selecting rows. The checkbox in the header selects or clears every
//! row, and selected rows are tinted.
//! @order 6

use gpui::{div, prelude::*, px, AnyElement, Context, FontWeight, Window};

use crate::ui::checkbox::Checkbox;
use crate::ui::table::{Table, TableColumn};

const PEOPLE: [(&str, &str, &str); 4] = [
    ("Sarah Chen", "sarah.chen@example.com", "Admin"),
    ("Marcus Rodriguez", "marcus.rodriguez@example.com", "User"),
    ("Priya Patel", "priya.patel@example.com", "User"),
    ("David Kim", "david.kim@example.com", "Editor"),
];

pub struct CheckboxTable {
    selected: [bool; 4],
}

// The first row starts selected, so `Default` is written out instead of derived.
impl Default for CheckboxTable {
    fn default() -> Self {
        Self { selected: [true, false, false, false] }
    }
}

impl Render for CheckboxTable {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let all = self.selected.iter().all(|&selected| selected);

        let mut table = Table::new()
            .id("checkbox-table")
            // shadcn's `w-8` column: an 8px inset, then the 16px box.
            .column(TableColumn::new("").width(px(32.)))
            // The widths an HTML table gives these columns' contents.
            .column(TableColumn::new("Name").width(px(175.)))
            .column(TableColumn::new("Email").width(px(292.)))
            .column(TableColumn::new("Role").width(px(75.)))
            .header([
                Checkbox::new("checkbox-table-all", all)
                    .on_toggle(cx.listener(|this, checked: &bool, _, cx| {
                        this.selected = [*checked; 4];
                        cx.notify();
                    }))
                    .into_any_element(),
                "Name".into_any_element(),
                "Email".into_any_element(),
                "Role".into_any_element(),
            ]);
        for (ix, (name, email, role)) in PEOPLE.into_iter().enumerate() {
            let cells: [AnyElement; 4] = [
                Checkbox::new(("checkbox-table-row", ix), self.selected[ix])
                    .on_toggle(cx.listener(move |this, checked: &bool, _, cx| {
                        this.selected[ix] = *checked;
                        cx.notify();
                    }))
                    .into_any_element(),
                div().font_weight(FontWeight::MEDIUM).child(name).into_any_element(),
                email.into_any_element(),
                role.into_any_element(),
            ];
            table = if self.selected[ix] { table.selected_row(cells) } else { table.row(cells) };
        }

        div().w(px(574.)).child(table)
    }
}
