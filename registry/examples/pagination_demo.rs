use gpui::{prelude::*, Context, Window};

use crate::ui::pagination::{Pagination, PaginationSlot};

const TOTAL_PAGES: usize = 10;

pub struct PaginationDemo {
    page: usize,
}

// Pages count from 1, so `Default` is written out instead of derived.
impl Default for PaginationDemo {
    fn default() -> Self {
        Self { page: 2 }
    }
}

impl Render for PaginationDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Three pages around the current one, then an ellipsis while more pages follow.
        let first = self.page.saturating_sub(1).clamp(1, TOTAL_PAGES.saturating_sub(2).max(1));
        let last = (first + 2).min(TOTAL_PAGES);
        let mut slots: Vec<PaginationSlot> = (first..=last).map(PaginationSlot::Page).collect();
        if last < TOTAL_PAGES {
            slots.push(PaginationSlot::Ellipsis);
        }

        Pagination::new("pagination-demo", self.page, TOTAL_PAGES)
            .slots(slots)
            .on_change(cx.listener(|this, page: &usize, _, cx| {
                this.page = *page;
                cx.notify();
            }))
    }
}
