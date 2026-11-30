use gpui::{div, prelude::*, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::pagination::Pagination;

const TOTAL_PAGES: usize = 12;

pub struct InvoiceList {
    page: usize,
}

// Pages count from 1, so `Default` is written out instead of derived.
impl Default for InvoiceList {
    fn default() -> Self {
        Self { page: 1 }
    }
}

impl Render for InvoiceList {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_4()
            .child(
                Pagination::new("invoices", self.page, TOTAL_PAGES).on_change(cx.listener(
                    |this, page: &usize, _, cx| {
                        this.page = *page;
                        cx.notify();
                    },
                )),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(format!("Page {} of {TOTAL_PAGES}", self.page)),
            )
    }
}
