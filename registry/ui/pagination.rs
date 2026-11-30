use std::rc::Rc;

use gpui::{
    div, prelude::*, px, svg, AnyElement, App, ElementId, FontWeight, Pixels, SharedString, Window,
};

use crate::theme::ActiveTheme;

type ChangeHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

// Lucide icons. GPUI paints SVGs as a mask tinted with the text color.
const CHEVRON_LEFT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m15 18-6-6 6-6"/></svg>"#;
const CHEVRON_RIGHT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>"#;
const ELLIPSIS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/><circle cx="5" cy="12" r="1"/></svg>"#;

const ITEM: Pixels = px(36.0);
/// Up to this many pages are listed in full; beyond it, runs of pages collapse into an ellipsis.
const MAX_SLOTS: usize = 7;

#[derive(Clone, Copy, PartialEq)]
enum Slot {
    Page(usize),
    Gap,
}

/// Page navigation with previous/next links. Pages are numbered from 1. The parent view
/// owns `page` and updates it in `on_change`; out-of-range pages are clamped for display.
#[derive(IntoElement)]
pub struct Pagination {
    id: ElementId,
    page: usize,
    total_pages: usize,
    on_change: Option<ChangeHandler>,
    controls: bool,
    page_numbers: bool,
    icon_only: bool,
}

impl Pagination {
    pub fn new(id: impl Into<ElementId>, page: usize, total_pages: usize) -> Self {
        Self {
            id: id.into(),
            page,
            total_pages,
            on_change: None,
            controls: true,
            page_numbers: true,
            icon_only: false,
        }
    }

    /// Shows the Previous and Next links. On by default; turn off for a bare row of page numbers.
    pub fn controls(mut self, controls: bool) -> Self {
        self.controls = controls;
        self
    }

    /// Shows the numbered page links. On by default; turn off to page with Previous and Next
    /// alone, as in data tables.
    pub fn page_numbers(mut self, page_numbers: bool) -> Self {
        self.page_numbers = page_numbers;
        self
    }

    /// Draws Previous and Next as square chevron buttons without their labels.
    pub fn icon_only(mut self, icon_only: bool) -> Self {
        self.icon_only = icon_only;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

/// Always `MAX_SLOTS` wide once collapsed, so the row doesn't change width as you page.
fn slots(page: usize, total: usize) -> Vec<Slot> {
    if total <= MAX_SLOTS {
        return (1..=total).map(Slot::Page).collect();
    }
    let near_start = page <= 4;
    let near_end = page + 3 >= total;
    let middle: Vec<usize> = if near_start {
        (2..=5).collect()
    } else if near_end {
        (total - 4..total).collect()
    } else {
        (page - 1..=page + 1).collect()
    };
    let mut slots = vec![Slot::Page(1)];
    if !near_start {
        slots.push(Slot::Gap);
    }
    slots.extend(middle.into_iter().map(Slot::Page));
    if !near_end {
        slots.push(Slot::Gap);
    }
    slots.push(Slot::Page(total));
    slots
}

impl RenderOnce for Pagination {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let total = self.total_pages;
        let page = self.page.clamp(1, total.max(1));
        let handler = self.on_change;

        let icon = |data: &'static [u8]| svg().data(data).flex_none().size(px(16.0)).text_color(theme.foreground);

        // Every clickable item shares the ghost button look; the current page is outlined.
        let item = |id: SharedString, target: Option<usize>, active: bool| {
            let clickable = target.is_some();
            // The current page isn't a link, but it shouldn't look disabled either.
            let disabled = !clickable && !active;
            div()
                .id(ElementId::Name(id))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .gap_1()
                .h(ITEM)
                .min_w(ITEM)
                .rounded(theme.radius)
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.foreground)
                .when(active, |this| {
                    this.border_1().border_color(theme.input).bg(theme.background).shadow_xs()
                })
                .when(disabled, |this| this.opacity(0.5).cursor_not_allowed())
                .when(clickable, |this| {
                    this.cursor_pointer().hover(|style| style.bg(theme.accent))
                })
                .when_some(target.zip(handler.clone()), |this, (target, handler)| {
                    this.on_click(move |_, window, cx| handler(&target, window, cx))
                })
        };

        let icon_only = self.icon_only;
        let mut children: Vec<AnyElement> = Vec::new();
        if self.controls {
            let previous = item("previous".into(), (page > 1).then(|| page - 1), false)
                .child(icon(CHEVRON_LEFT));
            children.push(
                if icon_only {
                    previous
                } else {
                    previous.pl(px(10.0)).pr(px(12.0)).child("Previous")
                }
                .into_any_element(),
            );
        }
        if self.page_numbers {
            for (ix, slot) in slots(page, total).into_iter().enumerate() {
                children.push(match slot {
                    Slot::Page(number) => {
                        let active = number == page;
                        item(format!("page-{number}").into(), (!active).then_some(number), active)
                            .child(number.to_string())
                            .into_any_element()
                    }
                    Slot::Gap => div()
                        .id(("gap", ix))
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .size(ITEM)
                        .child(icon(ELLIPSIS))
                        .into_any_element(),
                });
            }
        }
        if self.controls {
            let next = item("next".into(), (page < total).then(|| page + 1), false);
            children.push(
                if icon_only {
                    next
                } else {
                    next.pl(px(12.0)).pr(px(10.0)).child("Next")
                }
                .child(icon(CHEVRON_RIGHT))
                .into_any_element(),
            );
        }

        div().id(self.id).flex().items_center().gap_1().children(children)
    }
}
