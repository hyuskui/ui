use gpui::{div, prelude::*, px, ClipboardItem, Context, FontWeight, SharedString, Window};

use crate::icons::{icon, ELLIPSIS};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::data_table::{DataColumn, DataTable, DataTableState};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};
use crate::ui::input::TextInput;
use crate::ui::popover::Align;

struct Payment {
    id: &'static str,
    amount: u32,
    status: &'static str,
    email: &'static str,
}

const PAYMENTS: [Payment; 5] = [
    Payment { id: "m5gr84i9", amount: 316, status: "success", email: "ken99@example.com" },
    Payment { id: "3u1reuv4", amount: 242, status: "success", email: "Abe45@example.com" },
    Payment { id: "derv1ws0", amount: 837, status: "processing", email: "Monserrat44@example.com" },
    Payment { id: "5kma53ae", amount: 874, status: "success", email: "Silas22@example.com" },
    Payment { id: "bhqecj4p", amount: 721, status: "failed", email: "carmella@example.com" },
];

/// `capitalize`: the first letter upper-cased.
fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map(|first| first.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

#[derive(Default)]
pub struct DataTableDemo {
    table: DataTableState,
    /// The payment whose actions menu is open.
    actions_open: Option<&'static str>,
}

impl Render for DataTableDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Keyed state redraws this view whenever the input changes, so the rows re-filter as you type.
        let filter = window.use_keyed_state("data-table-demo-filter", cx, |_, cx| {
            TextInput::new(cx).placeholder("Filter emails...")
        });
        let view = cx.entity().downgrade();
        let actions_open = self.actions_open;
        let fg = cx.theme().foreground;

        let actions = move |payment: &Payment| {
            let id = payment.id;
            let view = view.clone();
            let set_open = move |open: bool, cx: &mut gpui::App| {
                view.update(cx, |this, cx| {
                    this.actions_open = open.then_some(id);
                    cx.notify();
                })
                .ok();
            };
            let close = set_open.clone();
            // A ghost `icon-xs` button.
            let trigger = Button::new(SharedString::from(format!("actions-{id}")), "")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Xs)
                .icon_only()
                .leading(icon(ELLIPSIS).text_color(fg));
            DropdownMenu::new(SharedString::from(format!("actions-menu-{id}")), actions_open == Some(id))
                .trigger(trigger)
                .align(Align::End)
                .width(px(176.0))
                .on_open_change(move |open: &bool, _, cx| set_open(*open, cx))
                .label("Actions")
                .item(MenuItem::new("Copy payment ID").on_select(move |_, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(id.to_string()));
                    close(false, cx);
                }))
                .separator()
                .item(MenuItem::new("View customer"))
                .item(MenuItem::new("View payment details"))
        };

        let table = DataTable::new(
            "data-table-demo",
            PAYMENTS,
            |payment: &Payment| SharedString::from(payment.id),
            self.table.clone(),
        )
        .selectable(true)
        .column_menu(true)
        .filter(filter, |payment, query| {
            payment.email.to_lowercase().contains(&query.to_lowercase())
        })
        .column(DataColumn::new("status", "Status", |payment: &Payment| capitalize(payment.status)))
        .column(
            DataColumn::new("email", "Email", |payment: &Payment| payment.email.to_lowercase())
                .sort_by_key(|payment| payment.email.to_lowercase()),
        )
        .column(
            DataColumn::new("amount", "Amount", |payment: &Payment| {
                div().font_weight(FontWeight::MEDIUM).child(format!("${}.00", payment.amount))
            })
            .align_end(),
        )
        .column(DataColumn::new("actions", "", actions).hideable(false))
        .on_change(cx.listener(|this, state: &DataTableState, _, cx| {
            this.table = state.clone();
            cx.notify();
        }));

        div().w_full().max_w(px(574.0)).child(table)
    }
}
