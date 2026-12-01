use gpui::{div, prelude::*, px, FontWeight};

use crate::ui::table::{Table, TableColumn};

const INVOICES: [[&str; 4]; 7] = [
    ["INV001", "Paid", "Credit Card", "$250.00"],
    ["INV002", "Pending", "PayPal", "$150.00"],
    ["INV003", "Unpaid", "Bank Transfer", "$350.00"],
    ["INV004", "Paid", "Credit Card", "$450.00"],
    ["INV005", "Paid", "PayPal", "$550.00"],
    ["INV006", "Pending", "Bank Transfer", "$200.00"],
    ["INV007", "Unpaid", "Credit Card", "$300.00"],
];

pub fn table_demo() -> impl IntoElement {
    let table = Table::new()
        .id("table-demo")
        .column(TableColumn::new("Invoice").width(px(100.0)))
        .column(TableColumn::new("Status"))
        .column(TableColumn::new("Method"))
        .column(TableColumn::new("Amount").align_end());

    div().w(px(558.0)).child(
        INVOICES
            .into_iter()
            .fold(table, |table, [invoice, status, method, amount]| {
                table.row([
                    div().font_weight(FontWeight::MEDIUM).child(invoice),
                    div().child(status),
                    div().child(method),
                    div().child(amount),
                ])
            })
            .footer(["Total", "", "", "$2,500.00"])
            .caption("A list of your recent invoices."),
    )
}
