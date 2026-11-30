use gpui::{div, prelude::*, px, Context, FontWeight, SharedString, Window};

use crate::ui::data_table::{DataColumn, DataTable, DataTableState};
use crate::ui::input::TextInput;

struct Payment {
    id: &'static str,
    amount: u32,
    status: &'static str,
    email: &'static str,
}

const PAYMENTS: [Payment; 8] = [
    Payment { id: "m5gr84i9", amount: 316, status: "Success", email: "ken99@example.com" },
    Payment { id: "3u1reuv4", amount: 242, status: "Success", email: "abe45@example.com" },
    Payment { id: "derv1ws0", amount: 837, status: "Processing", email: "monserrat44@example.com" },
    Payment { id: "5kma53ae", amount: 874, status: "Success", email: "silas22@example.com" },
    Payment { id: "bhqecj4p", amount: 721, status: "Failed", email: "carmella@example.com" },
    Payment { id: "p0x7c2rd", amount: 158, status: "Pending", email: "jamal71@example.com" },
    Payment { id: "w8n3k1vz", amount: 590, status: "Success", email: "olivia.m@example.com" },
    Payment { id: "q4t9h6ue", amount: 63, status: "Failed", email: "noah.b@example.com" },
];

#[derive(Default)]
pub struct PaymentsTable {
    table: DataTableState,
}

impl Render for PaymentsTable {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Keyed state redraws this view whenever the input changes, so the rows re-filter as you type.
        let filter = window.use_keyed_state("payments-filter", cx, |_, cx| {
            TextInput::new(cx).placeholder("Filter emails...")
        });

        let table = DataTable::new(
            "payments",
            PAYMENTS,
            |payment: &Payment| SharedString::from(payment.id),
            self.table.clone(),
        )
        .selectable(true)
        .page_size(4)
        .filter(filter, |payment, query| {
            payment.email.to_lowercase().contains(&query.to_lowercase())
        })
        .column(DataColumn::new("status", "Status", |payment: &Payment| payment.status).width(px(120.0)))
        .column(
            DataColumn::new("email", "Email", |payment: &Payment| payment.email)
                .sort_by_key(|payment| payment.email),
        )
        .column(
            DataColumn::new("amount", "Amount", |payment: &Payment| {
                div().font_weight(FontWeight::MEDIUM).child(format!("${}.00", payment.amount))
            })
            .width(px(120.0))
            .align_end()
            .sort_by_key(|payment| payment.amount),
        )
        .on_change(cx.listener(|this, state: &DataTableState, _, cx| {
            this.table = state.clone();
            cx.notify();
        }));

        // A fixed height keeps the filter from jumping as the rows it matches shrink.
        div().w(px(600.0)).h(px(296.0)).child(table)
    }
}
