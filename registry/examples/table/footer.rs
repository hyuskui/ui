//! Footer
//!
//! `footer` adds a summary row under the body, such as a total. Pass `""` for cells to leave
//! blank.
//! @order 1

use gpui::{div, prelude::*, px};

use crate::ui::table::{Table, TableColumn};

const INVOICES: [[&str; 4]; 3] = [
    ["INV001", "Paid", "Credit Card", "$250.00"],
    ["INV002", "Pending", "PayPal", "$150.00"],
    ["INV003", "Unpaid", "Bank Transfer", "$2,100.00"],
];

pub fn table_footer() -> impl IntoElement {
    let table = Table::new().id("table-footer")
        .column(TableColumn::new("Invoice").width(px(100.0)))
        .column(TableColumn::new("Status"))
        .column(TableColumn::new("Method"))
        .column(TableColumn::new("Amount").align_end());

    div().w(px(520.0)).child(
        INVOICES
            .into_iter()
            .fold(table, |table, invoice| table.row(invoice))
            .footer(["Total", "", "", "$2,500.00"]),
    )
}
