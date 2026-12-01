use std::{rc::Rc, sync::Arc, time::Duration};

use gpui::{
    div, prelude::*, px, AnyElement, App, ElementId, FontWeight, Pixels, SharedString, Window,
};

use crate::icons::{icon, CHEVRON_DOWN, CHEVRON_UP};
use crate::theme::ActiveTheme;
use crate::ui::popover::{animation_clock, cubic_bezier};

type ToggleHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

/// shadcn's `animate-accordion-down` / `-up`: the panel's height over 200ms, `ease-out`.
const SLIDE: Duration = Duration::from_millis(200);

fn ease_out(t: f32) -> f32 {
    cubic_bezier(0.0, 0.0, 0.58, 1.0, t)
}

/// A vertically stacked set of collapsible sections. The parent view owns which items are
/// open and updates them in `on_toggle`, so it decides whether one or many can be open.
#[derive(IntoElement)]
pub struct Accordion {
    id: ElementId,
    items: Vec<(SharedString, AnyElement)>,
    open: Vec<usize>,
    disabled: Vec<usize>,
    item_padding_x: Pixels,
    on_toggle: Option<ToggleHandler>,
}

impl Accordion {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            open: Vec::new(),
            disabled: Vec::new(),
            item_padding_x: px(0.0),
            on_toggle: None,
        }
    }

    pub fn item(mut self, title: impl Into<SharedString>, content: impl IntoElement) -> Self {
        self.items.push((title.into(), content.into_any_element()));
        self
    }

    /// Indices of the expanded items. An `Option<usize>` works for single-open accordions.
    pub fn open(mut self, open: impl IntoIterator<Item = usize>) -> Self {
        self.open = open.into_iter().collect();
        self
    }

    /// Indices of items that can't be toggled. They are dimmed and ignore clicks.
    pub fn disabled(mut self, disabled: impl IntoIterator<Item = usize>) -> Self {
        self.disabled = disabled.into_iter().collect();
        self
    }

    /// Horizontal padding inside each item, e.g. for an accordion in a bordered box. The
    /// dividers still run edge to edge.
    pub fn item_padding_x(mut self, padding: impl Into<Pixels>) -> Self {
        self.item_padding_x = padding.into();
        self
    }

    /// Receives the index of the item whose header was clicked.
    pub fn on_toggle(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }
}

/// A panel's height transition, kept across frames. It starts at its target, so an item that
/// is open when it mounts doesn't slide open.
#[derive(Default)]
struct Slide {
    natural: Option<Pixels>,
    mounted: bool,
    open: bool,
    /// The share of the natural height shown when the current transition began.
    from: f32,
    since: Duration,
}

impl Slide {
    fn value(&self, now: Duration) -> f32 {
        let target = if self.open { 1.0 } else { 0.0 };
        let span = (target - self.from).abs();
        if span == 0.0 {
            return target;
        }
        // An interrupted slide only has the rest of the way to go.
        let t = (now.saturating_sub(self.since).as_secs_f32() / (SLIDE.as_secs_f32() * span)).min(1.0);
        self.from + (target - self.from) * ease_out(t)
    }

    fn update(&mut self, open: bool, window: &Window, cx: &App) -> f32 {
        let now = animation_clock(cx);
        if !self.mounted || cx.reduce_motion() {
            self.mounted = true;
            self.open = open;
            self.from = if open { 1.0 } else { 0.0 };
        } else if open != self.open {
            self.from = self.value(now);
            self.open = open;
            self.since = now;
        }
        let value = self.value(now);
        if value != if open { 1.0 } else { 0.0 } {
            window.request_animation_frame();
        }
        value
    }
}

impl RenderOnce for Accordion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (border, fg, icon_color) = {
            let theme = cx.theme();
            (theme.border, theme.foreground, theme.muted_foreground)
        };
        let last = self.items.len().saturating_sub(1);
        let padding_x = self.item_padding_x;

        div()
            .id(self.id.clone())
            .w_full()
            .flex()
            .flex_col()
            .text_sm()
            .line_height(px(20.0))
            .text_color(fg)
            .children(self.items.into_iter().enumerate().map(|(ix, (title, content))| {
                let open = self.open.contains(&ix);
                let disabled = self.disabled.contains(&ix);
                let handler = self.on_toggle.clone().filter(|_| !disabled);

                // shadcn swaps a chevron-down for a chevron-up rather than turning it.
                let trigger = div()
                    .id(ix)
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap_4()
                    .py(px(11.0))
                    .font_weight(FontWeight::MEDIUM)
                    .when(disabled, |this| this.opacity(0.5))
                    .when(!disabled, |this| this.cursor_pointer().hover(|style| style.underline()))
                    .when_some(handler, |this, handler| {
                        this.on_click(move |_, window, cx| handler(&ix, window, cx))
                    })
                    .child(title)
                    .child(icon(if open { CHEVRON_UP } else { CHEVRON_DOWN }).text_color(icon_color));

                let key = ElementId::NamedChild(Arc::new(self.id.clone()), format!("panel-{ix}").into());
                let slide = window.use_keyed_state(key, cx, |_, _| Slide::default());
                let (shown, natural) = slide.update(cx, |slide, cx| (slide.update(open, window, cx), slide.natural));
                let panel = div()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .on_children_prepainted(move |bounds, _, cx| {
                        let measured = bounds.first().map(|b| b.size.height);
                        slide.update(cx, |slide, cx| {
                            if slide.natural != measured {
                                slide.natural = measured;
                                cx.notify();
                            }
                        });
                    })
                    .child(div().flex_none().pb(px(10.0)).child(content))
                    .map(|this| match natural {
                        Some(full) => this.h(full * shown),
                        // Not measured yet: show open panels at their natural height.
                        None if open => this,
                        None => this.h(px(0.0)),
                    });

                div()
                    .flex()
                    .flex_col()
                    .px(padding_x)
                    .when(ix != last, |this| this.border_b_1().border_color(border))
                    .child(trigger)
                    .child(panel)
            }))
    }
}
