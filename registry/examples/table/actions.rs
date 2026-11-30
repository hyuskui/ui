//! Actions
//!
//! Cells take any element, so a row can end in a `DropdownMenu` of actions. The view tracks
//! which row's menu is open.
//! @order 2

use gpui::{div, prelude::*, px, svg, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};
use crate::ui::popover::Align;
use crate::ui::table::{Table, TableColumn};
use crate::icons::ELLIPSIS;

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
        let theme = cx.theme().clone();
        let accent = theme.accent;

        let mut table = Table::new().id("table-actions")
            .column(TableColumn::new("Product"))
            .column(TableColumn::new("Price").width(px(110.0)).align_end())
            .column(TableColumn::new("").width(px(52.0)).align_end());

        for (ix, (product, price)) in PRODUCTS.into_iter().enumerate() {
            let trigger = div()
                .id(("table-actions-trigger", ix))
                .size(px(32.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme.radius)
                .cursor_pointer()
                .hover(move |style| style.bg(accent))
                .child(svg().data(ELLIPSIS).size(px(16.0)).text_color(theme.foreground));

            let menu = DropdownMenu::new(("table-actions-menu", ix), self.open == Some(ix))
                .trigger(trigger)
                .align(Align::End)
                .width(px(160.0))
                .on_open_change(cx.listener(move |this, open: &bool, _, cx| {
                    this.open = open.then_some(ix);
                    cx.notify();
                }))
                .item(MenuItem::new("Edit"))
                .item(MenuItem::new("Duplicate"))
                .separator()
                .item(MenuItem::new("Delete").destructive(true));

            table = table.row([
                div().child(product).into_any_element(),
                div().child(price).into_any_element(),
                menu.into_any_element(),
            ]);
        }

        // Top-aligned so the menus have room to open downward in the preview.
        div().h(px(300.0)).w(px(440.0)).child(table)
    }
}
