use std::{cell::Cell, rc::Rc, sync::Arc};

use gpui::{
    div, prelude::*, px, svg, AnimationExt, AnyElement, App, ElementId, Entity, FontWeight, Hsla,
    Interpolate, Pixels, SharedString, SpringAnimation, SpringAnimationElement, SpringConfig,
    Div, Stateful, Window,
};

use crate::theme::ActiveTheme;
use crate::icons::{CHEVRON_LEFT, CHEVRON_RIGHT, ELLIPSIS};

type ChangeHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;
/// An item's transition key, state and target colors, applied once it has its content.
type Eased = (ElementId, Entity<Ease>, Paint);

/// shadcn's `icon` button size (`size-8`), which every page link and the ellipsis share.
const ITEM: Pixels = px(32.0);
/// `gap-0.5` between items.
const GAP: Pixels = px(2.0);
/// Up to this many pages are listed in full; beyond it, runs of pages collapse into an ellipsis.
const MAX_SLOTS: usize = 7;

/// One place in the row of page links.
#[derive(Clone, Copy, PartialEq)]
pub enum PaginationSlot {
    Page(usize),
    /// A run of pages left out, drawn as an ellipsis.
    Ellipsis,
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
    slots: Option<Vec<PaginationSlot>>,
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
            slots: None,
        }
    }

    /// Lists exactly these page links instead of the ones picked from the current page, e.g.
    /// `1 2 3 …` for a list whose length isn't known yet.
    pub fn slots(mut self, slots: impl IntoIterator<Item = PaginationSlot>) -> Self {
        self.slots = Some(slots.into_iter().collect());
        self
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
fn slots(page: usize, total: usize) -> Vec<PaginationSlot> {
    if total <= MAX_SLOTS {
        return (1..=total).map(PaginationSlot::Page).collect();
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
    let mut slots = vec![PaginationSlot::Page(1)];
    if !near_start {
        slots.push(PaginationSlot::Ellipsis);
    }
    slots.extend(middle.into_iter().map(PaginationSlot::Page));
    if !near_end {
        slots.push(PaginationSlot::Ellipsis);
    }
    slots.push(PaginationSlot::Page(total));
    slots
}

impl RenderOnce for Pagination {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let total = self.total_pages;
        let page = self.page.clamp(1, total.max(1));
        let handler = self.on_change;
        let group_id = Arc::new(self.id.clone());
        let clear = gpui::transparent_black();

        let icon = |data: &'static [u8]| svg().data(data).flex_none().size(px(16.0)).text_color(theme.foreground);

        // Every clickable item shares the ghost button look; the current page is outlined.
        // Colors ease between those looks and the hover, like shadcn's `transition-all`.
        let item = |id: SharedString,
                    target: Option<usize>,
                    active: bool,
                    window: &mut Window,
                    cx: &mut App| {
            let clickable = target.is_some();
            // The current page isn't a link, but it shouldn't look disabled either.
            let disabled = !clickable && !active;
            let key = ElementId::NamedChild(group_id.clone(), id.clone());
            let ease = ease_state(key.clone(), window, cx);
            let hovered = ease.read(cx).hovered && clickable;
            // nova's ghost button, and its outline one for the current page; both turn muted on
            // hover. Dark mode's outline is `bg-input/30` with an input-colored border.
            let light = theme.background.l > 0.5;
            let hover_bg = if light { theme.muted } else { theme.muted.opacity(0.5) };
            let paint = if active {
                Paint {
                    bg: if hovered { hover_bg } else if light { theme.background } else { theme.input.opacity(0.3) },
                    fg: theme.foreground,
                    border: if light { theme.border } else { theme.input },
                }
            } else if hovered {
                Paint { bg: hover_bg, fg: theme.foreground, border: clear }
            } else {
                Paint { bg: clear, fg: theme.foreground, border: clear }
            };
            let element = div()
                .id(ElementId::Name(id.clone()))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .gap(px(6.0))
                .h(ITEM)
                .min_w(ITEM)
                .rounded(theme.radius)
                .text_sm()
                .line_height(px(20.0))
                .font_weight(FontWeight::MEDIUM)
                // Every item keeps a border, clear unless it is the current page, so it can
                // fade in and sizes match.
                .border_1()
                .on_hover(track_hover(&ease))
                .when(disabled, |this| this.opacity(0.5).cursor_not_allowed())
                .when(clickable, |this| this.cursor_pointer())
                .when_some(target.zip(handler.clone()), |this, (target, handler)| {
                    this.on_click(move |_, window, cx| handler(&target, window, cx))
                });
            (element, (key, ease, paint))
        };
        // Adds the eased colors once the item has its content.
        let finish = |(element, (key, ease, paint)): (Stateful<Div>, Eased), cx: &mut App| {
            ease_to(element, key, &ease, paint, cx, |this, paint| {
                this.bg(paint.bg).text_color(paint.fg).border_color(paint.border)
            })
            .into_any_element()
        };

        let icon_only = self.icon_only;
        let mut children: Vec<AnyElement> = Vec::new();
        if self.controls {
            // Like shadcn's links, Previous and Next never disable: at either end they stay
            // live and land on the same page.
            let (previous, ease) =
                item("previous".into(), Some(page.saturating_sub(1).max(1)), false, window, cx);
            let previous = previous.child(icon(CHEVRON_LEFT));
            let previous = if icon_only {
                previous
            } else {
                previous.pl(px(6.0)).pr(px(10.0)).child("Previous")
            };
            children.push(finish((previous, ease), cx));
        }
        if self.page_numbers {
            let listed = self.slots.clone().unwrap_or_else(|| slots(page, total));
            for (ix, slot) in listed.into_iter().enumerate() {
                children.push(match slot {
                    PaginationSlot::Page(number) => {
                        let active = number == page;
                        let (element, ease) = item(
                            format!("page-{number}").into(),
                            (!active).then_some(number),
                            active,
                            window,
                            cx,
                        );
                        finish((element.child(number.to_string()), ease), cx)
                    }
                    PaginationSlot::Ellipsis => div()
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
            let (next, ease) =
                item("next".into(), Some((page + 1).min(total.max(1))), false, window, cx);
            let next = if icon_only {
                next
            } else {
                next.pl(px(10.0)).pr(px(6.0)).child("Next")
            };
            children.push(finish((next.child(icon(CHEVRON_RIGHT)), ease), cx));
        }

        div().id(self.id).flex().items_center().gap(GAP).children(children)
    }
}

/// shadcn's `transition-colors` (150ms) as a critically damped spring: quick, no overshoot.
const EASE: SpringConfig = SpringConfig::new(900.0, 60.0, 1.0);

/// The colors a control eases between as it is hovered or changes state.
#[derive(Clone, Copy, PartialEq)]
struct Paint {
    bg: Hsla,
    fg: Hsla,
    border: Hsla,
}

impl Paint {
    fn mix(self, to: Self, t: f32) -> Self {
        Self {
            bg: mix(self.bg, to.bg, t),
            fg: mix(self.fg, to.fg, t),
            border: mix(self.border, to.border, t),
        }
    }
}

/// Blends like CSS: a transparent end only fades the other color in or out, rather than
/// passing through a dark gray.
fn mix(from: Hsla, to: Hsla, t: f32) -> Hsla {
    let from = if from.a == 0.0 { to.opacity(0.0) } else { from };
    let to = if to.a == 0.0 { from.opacity(0.0) } else { to };
    Hsla::interpolate(from, to, t)
}

/// One control's hover flag and color transition, kept across frames.
#[derive(Default)]
struct Ease {
    hovered: bool,
    /// The colors eased from and to; `None` before the first render.
    from_to: Option<(Paint, Paint)>,
    /// Every new target moves the spring on by one, so an interrupted transition keeps its
    /// velocity; `start` is where the current one began.
    start: f32,
    run: f32,
    /// What the spring painted last and at which position, where the next transition starts.
    shown: Rc<Cell<Option<(Paint, f32)>>>,
}

fn ease_state(key: ElementId, window: &mut Window, cx: &mut App) -> Entity<Ease> {
    window.use_keyed_state(key, cx, |_, _| Ease::default())
}

/// An `on_hover` listener that records hover in `ease`, re-rendering only on a change.
fn track_hover(ease: &Entity<Ease>) -> impl Fn(&bool, &mut Window, &mut App) + 'static {
    let ease = ease.clone();
    move |hovered, _, cx| {
        ease.update(cx, |ease, cx| {
            if ease.hovered != *hovered {
                ease.hovered = *hovered;
                cx.notify();
            }
        })
    }
}

/// Paints `element` with colors easing toward `target` from whatever was showing, like a CSS
/// color transition. A newly mounted element starts at `target`, so nothing fades in on load.
fn ease_to<E: IntoElement + 'static>(
    element: E,
    id: ElementId,
    ease: &Entity<Ease>,
    target: Paint,
    cx: &mut App,
    paint: impl FnOnce(E, Paint) -> E + 'static,
) -> SpringAnimationElement<E> {
    let (from, start, run, shown) = ease.update(cx, |ease, _| {
        match ease.from_to {
            Some((_, to)) if to == target => {}
            Some((_, to)) => {
                let (shown, position) = ease.shown.get().unwrap_or((to, ease.run));
                ease.from_to = Some((shown, target));
                ease.start = position;
                ease.run += 1.0;
            }
            None => ease.from_to = Some((target, target)),
        }
        let from = ease.from_to.map_or(target, |(from, _)| from);
        (from, ease.start, ease.run, ease.shown.clone())
    });
    element.with_spring(id, SpringAnimation::new(EASE).to(run), move |element, position| {
        let span = run - start;
        let t = if span > 0.0 { ((position - start) / span).clamp(0.0, 1.0) } else { 1.0 };
        let now = from.mix(target, t);
        shown.set(Some((now, position)));
        paint(element, now)
    })
}
