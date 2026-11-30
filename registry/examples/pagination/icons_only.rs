//! Icons Only
//!
//! `page_numbers(false)` with `icon_only(true)` leaves two chevron buttons, the compact pager
//! that sits under data tables beside a rows-per-page picker.
//! @order 2

use gpui::{div, prelude::*, px, svg, Context, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};
use crate::ui::pagination::Pagination;

// Lucide's chevron-down. GPUI paints SVGs as a mask tinted with the text color.
const CHEVRON_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"#;

const TOTAL_ROWS: usize = 240;
const ROW_CHOICES: [usize; 3] = [10, 25, 50];

pub struct PaginationIconsOnly {
    page: usize,
    rows: usize,
    menu_open: bool,
}

// Pages count from 1, so `Default` is written out instead of derived.
impl Default for PaginationIconsOnly {
    fn default() -> Self {
        Self {
            page: 1,
            rows: 25,
            menu_open: false,
        }
    }
}

impl Render for PaginationIconsOnly {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let total_pages = TOTAL_ROWS.div_ceil(self.rows);

        let trigger = div()
            .id("pagination-icons-only-rows")
            .h(px(32.0))
            .w(px(72.0))
            .px_3()
            .flex()
            .items_center()
            .justify_between()
            .rounded(theme.radius)
            .border_1()
            .border_color(theme.input)
            .bg(theme.background)
            .shadow_xs()
            .cursor_pointer()
            .child(self.rows.to_string())
            .child(svg().data(CHEVRON_DOWN).size(px(14.0)).text_color(theme.muted_foreground));

        let mut menu = DropdownMenu::new("pagination-icons-only-menu", self.menu_open)
            .trigger(trigger)
            .width(px(96.0))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.menu_open = *open;
                cx.notify();
            }));
        for rows in ROW_CHOICES {
            menu = menu.item(MenuItem::new(rows.to_string()).on_select(cx.listener(
                move |this, _, _, cx| {
                    this.rows = rows;
                    this.page = 1;
                    cx.notify();
                },
            )));
        }

        // Top-aligned so the menu has room to open downward in the preview.
        div()
            .h(px(220.0))
            .w(px(440.0))
            .flex()
            .items_start()
            .justify_between()
            .text_sm()
            .text_color(theme.foreground)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().font_weight(FontWeight::MEDIUM).child("Rows per page"))
                    .child(menu),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .text_color(theme.muted_foreground)
                            .child(format!("Page {} of {total_pages}", self.page)),
                    )
                    .child(
                        Pagination::new("pagination-icons-only", self.page, total_pages)
                            .page_numbers(false)
                            .icon_only(true)
                            .on_change(cx.listener(|this, page: &usize, _, cx| {
                                this.page = *page;
                                cx.notify();
                            })),
                    ),
            )
    }
}
