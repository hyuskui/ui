use gpui::{div, prelude::*, px};

use crate::ui::table::{Table, TableColumn};

const INVOICES: [[&str; 4]; 4] = [
    ["INV001", "Paid", "Credit Card", "$250.00"],
    ["INV002", "Pending", "PayPal", "$150.00"],
    ["INV003", "Unpaid", "Bank Transfer", "$350.00"],
    ["INV004", "Paid", "Credit Card", "$450.00"],
];

pub fn table_demo() -> impl IntoElement {
    let table = Table::new().id("table-demo")
        .column(TableColumn::new("Invoice").width(px(100.0)))
        .column(TableColumn::new("Status"))
        .column(TableColumn::new("Method"))
        .column(TableColumn::new("Amount").align_end());

    div().w(px(520.0)).child(
        INVOICES
            .into_iter()
            .fold(table, |table, invoice| table.row(invoice))
            .footer(["Total", "", "", "$1,200.00"])
            .caption("A list of your recent invoices."),
    )
}
