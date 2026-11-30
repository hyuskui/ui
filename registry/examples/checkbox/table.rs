//! Table
//!
//! A checkbox column for selecting rows. The "Select all" checkbox above the table selects or
//! clears every row.
//! @order 5

use gpui::{div, prelude::*, px, AnyElement, Context, Window};

use crate::ui::checkbox::Checkbox;
use crate::ui::table::{Table, TableColumn};

const PEOPLE: [(&str, &str, &str); 4] = [
    ("Sarah Chen", "sarah.chen@example.com", "Admin"),
    ("Marcus Rodriguez", "marcus.rodriguez@example.com", "User"),
    ("Priya Patel", "priya.patel@example.com", "User"),
    ("David Kim", "david.kim@example.com", "Editor"),
];

#[derive(Default)]
pub struct CheckboxTable {
    selected: [bool; 4],
}

impl Render for CheckboxTable {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let all = self.selected.iter().all(|&selected| selected);
        let count = self.selected.iter().filter(|&&selected| selected).count();

        let mut table = Table::new()
            .column(TableColumn::new("").width(px(40.)))
            .column(TableColumn::new("Name"))
            .column(TableColumn::new("Email").width(px(240.)))
            .column(TableColumn::new("Role").width(px(80.)))
            .caption(format!("{count} of {} row(s) selected.", PEOPLE.len()));
        for (ix, (name, email, role)) in PEOPLE.into_iter().enumerate() {
            let cells: [AnyElement; 4] = [
                Checkbox::new(("checkbox-table-row", ix), self.selected[ix])
                    .on_toggle(cx.listener(move |this, checked: &bool, _, cx| {
                        this.selected[ix] = *checked;
                        cx.notify();
                    }))
                    .into_any_element(),
                name.into_any_element(),
                email.into_any_element(),
                role.into_any_element(),
            ];
            table = table.row(cells);
        }

        div()
            .w(px(560.))
            .flex()
            .flex_col()
            .gap_3()
            .child(
                Checkbox::new("checkbox-table-all", all)
                    .label("Select all")
                    .on_toggle(cx.listener(|this, checked: &bool, _, cx| {
                        this.selected = [*checked; 4];
                        cx.notify();
                    })),
            )
            .child(table)
    }
}
