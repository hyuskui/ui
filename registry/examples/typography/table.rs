//! Table
//!
//! Prose tables use the `Table` component: a header row, body rows and dividers.
//! @order 7

use gpui::{div, prelude::*, px};

use crate::ui::table::{Table, TableColumn};

const TREASURY: [[&str; 2]; 3] = [
    ["Empty", "Overflowing"],
    ["Modest", "Satisfied"],
    ["Full", "Ecstatic"],
];

pub fn typography_table() -> impl IntoElement {
    let table = Table::new()
        .column(TableColumn::new("King's Treasury"))
        .column(TableColumn::new("People's happiness"));

    div()
        .w(px(400.0))
        .child(TREASURY.into_iter().fold(table, |table, row| table.row(row)))
}
