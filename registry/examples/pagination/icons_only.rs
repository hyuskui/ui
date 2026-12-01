//! Icons Only
//!
//! `page_numbers(false)` leaves the Previous and Next links, the pager that sits under a
//! table beside a rows-per-page select.
//! @order 2

use gpui::{div, prelude::*, px, Context, FontWeight, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::pagination::Pagination;
use crate::ui::select::{Select, SelectOption};

const TOTAL_ROWS: usize = 240;
const ROW_CHOICES: [&str; 4] = ["10", "25", "50", "100"];

pub struct PaginationIconsOnly {
    page: usize,
    rows: SharedString,
    select_open: bool,
}

// Starts on page 2, so both links are live, as in shadcn's static example.
impl Default for PaginationIconsOnly {
    fn default() -> Self {
        Self { page: 2, rows: "25".into(), select_open: false }
    }
}

impl Render for PaginationIconsOnly {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let fg = cx.theme().foreground;
        let rows: usize = self.rows.parse().unwrap_or(25);
        let total_pages = TOTAL_ROWS.div_ceil(rows);

        let select = ROW_CHOICES
            .into_iter()
            .fold(Select::new("pagination-rows", Some(self.rows.clone()), self.select_open), |select, rows| {
                select.option(SelectOption::new(rows, rows))
            })
            .width(px(80.0))
            .align_item_with_trigger(false)
            .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                this.rows = value.clone();
                this.page = 1;
                cx.notify();
            }))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.select_open = *open;
                cx.notify();
            }));

        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .child(
                // A horizontal field at its content's width.
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .line_height(px(19.25))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(fg)
                            .child("Rows per page"),
                    )
                    .child(select),
            )
            .child(
                Pagination::new("pagination-icons-only", self.page, total_pages)
                    .page_numbers(false)
                    .on_change(cx.listener(|this, page: &usize, _, cx| {
                        this.page = *page;
                        cx.notify();
                    })),
            )
    }
}
