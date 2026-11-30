//! Simple
//!
//! `controls(false)` drops the Previous and Next links and leaves only the page numbers.
//! @order 1

use gpui::{prelude::*, Context, Window};

use crate::ui::pagination::Pagination;

const TOTAL_PAGES: usize = 5;

pub struct PaginationSimple {
    page: usize,
}

// Pages count from 1, so `Default` is written out instead of derived.
impl Default for PaginationSimple {
    fn default() -> Self {
        Self { page: 2 }
    }
}

impl Render for PaginationSimple {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Pagination::new("pagination-simple", self.page, TOTAL_PAGES)
            .controls(false)
            .on_change(cx.listener(|this, page: &usize, _, cx| {
                this.page = *page;
                cx.notify();
            }))
    }
}
