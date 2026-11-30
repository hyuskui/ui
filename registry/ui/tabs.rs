use std::{rc::Rc, time::Duration};

use gpui::{
    Animation, AnimationExt, AnyElement, App, Bounds, ElementId, FontWeight, Pixels, SharedString,
    Window, div, ease_out_quint, prelude::*, px,
};

use crate::theme::ActiveTheme;

type SelectHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

const SLIDE: Duration = Duration::from_millis(200);
const INSET: Pixels = px(3.0);
/// Thickness of the `Line` variant's indicator.
const LINE: Pixels = px(2.0);

/// How the tab list and its active indicator are drawn.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum TabsVariant {
    /// A muted segmented track with a raised pill behind the active tab.
    #[default]
    Default,
    /// No track: a thin line under the active tab (beside it when vertical).
    Line,
}

/// The direction the tabs are laid out in.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum TabsOrientation {
    /// Tabs in a row.
    #[default]
    Horizontal,
    /// Tabs in a column, each as wide as the widest one. Put the panel beside the list.
    Vertical,
}

struct Tab {
    label: SharedString,
    icon: Option<AnyElement>,
}

/// A segmented tab list. The parent view owns `selected` and renders the active panel.
/// The active pill slides between tabs when the selection changes.
#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    tabs: Vec<Tab>,
    selected: usize,
    variant: TabsVariant,
    orientation: TabsOrientation,
    disabled: Vec<usize>,
    on_select: Option<SelectHandler>,
}

/// Remembered across frames: where each tab was laid out, and which tab the pill is leaving.
struct TabsState {
    tab_bounds: Vec<Bounds<Pixels>>,
    current: usize,
    previous: usize,
    /// Bumped on every selection change so the slide animation restarts.
    generation: usize,
}

impl Tabs {
    pub fn new(id: impl Into<ElementId>, selected: usize) -> Self {
        Self {
            id: id.into(),
            tabs: Vec::new(),
            selected,
            variant: TabsVariant::default(),
            orientation: TabsOrientation::default(),
            disabled: Vec::new(),
            on_select: None,
        }
    }

    pub fn tab(mut self, label: impl Into<SharedString>) -> Self {
        self.tabs.push(Tab {
            label: label.into(),
            icon: None,
        });
        self
    }

    /// A tab with an icon before its label. Size the icon to 16px and give it the color it
    /// should have; GPUI doesn't pass text color down to SVGs.
    pub fn tab_with_icon(mut self, icon: impl IntoElement, label: impl Into<SharedString>) -> Self {
        self.tabs.push(Tab {
            label: label.into(),
            icon: Some(icon.into_any_element()),
        });
        self
    }

    /// Draws the list as a segmented track (the default) or with an underline.
    pub fn variant(mut self, variant: TabsVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Lays the tabs out in a row (the default) or a column.
    pub fn orientation(mut self, orientation: TabsOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Tab indices that are dimmed and can't be selected.
    pub fn disabled(mut self, indices: impl IntoIterator<Item = usize>) -> Self {
        self.disabled = indices.into_iter().collect();
        self
    }

    pub fn on_select(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Tabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let selected = self.selected;
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| TabsState {
            tab_bounds: Vec::new(),
            current: selected,
            previous: selected,
            generation: 0,
        });
        state.update(cx, |state, _| {
            if state.current != selected {
                state.previous = state.current;
                state.current = selected;
                state.generation += 1;
            }
        });
        let (tab_bounds, previous, generation) = {
            let state = state.read(cx);
            (state.tab_bounds.clone(), state.previous, state.generation)
        };

        let theme = cx.theme();
        let (pill_bg, active_fg, idle_fg) =
            (theme.background, theme.foreground, theme.muted_foreground);
        let vertical = self.orientation == TabsOrientation::Vertical;
        let line = self.variant == TabsVariant::Line;
        let inset = if line { px(0.0) } else { INSET };

        // Each tab's offset along the list from the first tab, and its length on that axis.
        let slot = |ix: usize| {
            let first = tab_bounds.first()?;
            tab_bounds.get(ix).map(|b| {
                if vertical {
                    (b.origin.y - first.origin.y, b.size.height)
                } else {
                    (b.origin.x - first.origin.x, b.size.width)
                }
            })
        };
        let indicator = slot(selected).map(|to| {
            let from = slot(previous).unwrap_or(to);
            let base = div().absolute();
            let base = match (line, vertical) {
                (false, false) => base.top(INSET).bottom(INSET),
                (false, true) => base.left(INSET).right(INSET),
                (true, false) => base.bottom_0().h(LINE),
                (true, true) => base.right_0().w(LINE),
            };
            base.when(!line, |this| this.rounded(px(6.0)).bg(pill_bg).shadow_sm())
                .when(line, |this| this.rounded_full().bg(active_fg))
                .with_animation(
                    ("tab-pill", generation),
                    Animation::new(SLIDE).with_easing(ease_out_quint()),
                    move |pill, t| {
                        let offset = inset + from.0 + (to.0 - from.0) * t;
                        let length = from.1 + (to.1 - from.1) * t;
                        if vertical {
                            pill.top(offset).h(length)
                        } else {
                            pill.left(offset).w(length)
                        }
                    },
                )
        });
        // Until the first layout is measured there is no pill, so paint the active tab directly.
        let measured = indicator.is_some();

        let disabled = Rc::new(self.disabled);
        let row = div()
            .flex()
            .gap(px(2.0))
            .when(vertical, |this| this.flex_col().items_stretch())
            .when(!vertical, |this| this.items_center().h_full())
            .on_children_prepainted({
                let state = state.clone();
                move |bounds, _, cx| {
                    state.update(cx, |state, cx| {
                        if state.tab_bounds != bounds {
                            state.tab_bounds = bounds;
                            cx.notify();
                        }
                    });
                }
            })
            .children(self.tabs.into_iter().enumerate().map(|(ix, tab)| {
                let active = ix == selected;
                let is_disabled = disabled.contains(&ix);
                let handler = self.on_select.clone().filter(|_| !is_disabled);
                div()
                    .id(ix)
                    .flex()
                    .items_center()
                    .gap_2()
                    .px(px(12.0))
                    .rounded(px(6.0))
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .when(vertical, |this| this.h(px(30.0)))
                    .when(!vertical, |this| this.h_full())
                    .text_color(if active { active_fg } else { idle_fg })
                    .when(active && !measured && !line, |this| this.bg(pill_bg).shadow_sm())
                    .when(is_disabled, |this| this.opacity(0.5).cursor_not_allowed())
                    .when(!is_disabled, |this| this.cursor_pointer())
                    .when(!active && !is_disabled, |this| {
                        this.hover(move |style| style.text_color(active_fg))
                    })
                    .when_some(handler, |this, handler| {
                        this.on_click(move |_, window, cx| handler(&ix, window, cx))
                    })
                    .children(tab.icon)
                    .child(tab.label)
            }));

        div()
            .id(self.id)
            .relative()
            .flex()
            .p(inset)
            .when(!vertical, |this| this.items_center().h(px(36.0)))
            .when(vertical, |this| this.flex_col())
            .when(!line, |this| this.rounded(theme.radius).bg(theme.muted))
            .children(indicator)
            .child(row)
    }
}
