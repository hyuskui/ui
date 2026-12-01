//! Actions
//!
//! Cells take any element, so a row can end in a `DropdownMenu` of actions. The view tracks
//! which row's menu is open.
//! @order 2

use gpui::{div, prelude::*, px, Context, FontWeight, Window};

use crate::icons::{icon, ELLIPSIS};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};
use crate::ui::popover::Align;
use crate::ui::table::{Table, TableColumn};

const PRODUCTS: [(&str, &str); 3] = [
    ("Wireless Mouse", "$29.99"),
    ("Mechanical Keyboard", "$129.99"),
    ("USB-C Hub", "$49.99"),
];

#[derive(Default)]
pub struct TableActions {
    open: Option<usize>,
}

impl Render for TableActions {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let fg = cx.theme().foreground;
        let mut table = Table::new()
            .id("table-actions")
            .column(TableColumn::new("Product"))
            .column(TableColumn::new("Price"))
            .column(TableColumn::new("Actions").align_end());

        for (ix, (product, price)) in PRODUCTS.into_iter().enumerate() {
            // shadcn's ghost icon button, `size-8`.
            let trigger = Button::new(("table-actions-trigger", ix), "")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Md)
                .icon_only()
                .leading(icon(ELLIPSIS).text_color(fg));

            let menu = DropdownMenu::new(("table-actions-menu", ix), self.open == Some(ix))
                .trigger(trigger)
                .align(Align::End)
                .on_open_change(cx.listener(move |this, open: &bool, _, cx| {
                    this.open = open.then_some(ix);
                    cx.notify();
                }))
                .item(MenuItem::new("Edit"))
                .item(MenuItem::new("Duplicate"))
                .separator()
                .item(MenuItem::new("Delete").destructive(true));

            table = table.row([
                div().font_weight(FontWeight::MEDIUM).child(product).into_any_element(),
                div().child(price).into_any_element(),
                menu.into_any_element(),
            ]);
        }

        div().w(px(558.0)).child(table)
    }
}
