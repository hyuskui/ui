use std::{f32::consts::PI, rc::Rc, sync::Arc};

use gpui::{
    canvas, div, point, prelude::*, px, AnimationExt, AnyElement, App, ElementId, FontWeight,
    Hsla, PathBuilder, Pixels, SharedString, SpringAnimation, SpringConfig, Window,
};

use crate::theme::ActiveTheme;

type ToggleHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

/// Critically damped (damping = 2 * sqrt(stiffness)), so the chevron and the panel settle in
/// ~250ms without bouncing.
const CHEVRON_SPRING: SpringConfig = SpringConfig::new(400.0, 40.0, 1.0);

/// A vertically stacked set of collapsible sections. The parent view owns which items are
/// open and updates them in `on_toggle`, so it decides whether one or many can be open.
#[derive(IntoElement)]
pub struct Accordion {
    id: ElementId,
    items: Vec<(SharedString, AnyElement)>,
    open: Vec<usize>,
    disabled: Vec<usize>,
    on_toggle: Option<ToggleHandler>,
}

impl Accordion {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            open: Vec::new(),
            disabled: Vec::new(),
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

    /// Receives the index of the item whose header was clicked.
    pub fn on_toggle(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Accordion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (border, fg, icon) = {
            let theme = cx.theme();
            (theme.border, theme.foreground, theme.muted_foreground)
        };
        let last = self.items.len().saturating_sub(1);

        // Each panel's natural height, measured after layout, so it can grow from 0 to it.
        let heights: Vec<_> = (0..self.items.len())
            .map(|ix| {
                let key = ElementId::NamedChild(Arc::new(self.id.clone()), format!("panel-{ix}").into());
                window.use_keyed_state(key, cx, |_, _| None::<Pixels>)
            })
            .collect();

        div()
            .id(self.id)
            .w_full()
            .flex()
            .flex_col()
            .text_sm()
            .text_color(fg)
            .children(self.items.into_iter().enumerate().map(|(ix, (title, content))| {
                let open = self.open.contains(&ix);
                let disabled = self.disabled.contains(&ix);
                let handler = self.on_toggle.clone().filter(|_| !disabled);

                let trigger = div()
                    .id(ix)
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .py_4()
                    .font_weight(FontWeight::MEDIUM)
                    .when(disabled, |this| this.opacity(0.5).cursor_not_allowed())
                    .when(!disabled, |this| this.cursor_pointer().hover(|style| style.underline()))
                    .when_some(handler, |this, handler| {
                        this.on_click(move |_, window, cx| handler(&ix, window, cx))
                    })
                    .child(title)
                    .child(
                        // A spring keeps the turn smooth when the item is toggled mid-turn, and
                        // a freshly mounted spring starts at its target, so nothing spins on load.
                        div().flex_none().size(px(16.0)).with_spring(
                            ("chevron", ix),
                            SpringAnimation::new(CHEVRON_SPRING).to(open),
                            move |this, phase| {
                                this.child(chevron_down(icon, phase.interpolate_clamped(0.0, PI)))
                            },
                        ),
                    );

                let height = heights[ix].clone();
                let measured = *height.read(cx);
                let panel = div()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .on_children_prepainted(move |bounds, _, cx| {
                        let natural = bounds.first().map(|b| b.size.height);
                        height.update(cx, |height, cx| {
                            if *height != natural {
                                *height = natural;
                                cx.notify();
                            }
                        });
                    })
                    .child(div().flex_none().pb_4().child(content))
                    .with_spring(
                        ("panel-spring", ix),
                        SpringAnimation::new(CHEVRON_SPRING).to(open),
                        move |this, phase| match measured {
                            Some(full) => this.h(phase.interpolate_clamped(px(0.0), full)),
                            // Not measured yet: show open panels at their natural height.
                            None if open => this,
                            None => this.h(px(0.0)),
                        },
                    );

                div()
                    .flex()
                    .flex_col()
                    .when(ix != last, |this| this.border_b_1().border_color(border))
                    .child(trigger)
                    .child(panel)
            }))
    }
}

/// Lucide's chevron-down, drawn as a path because the preview fonts carry no icon glyphs.
/// `angle` turns it clockwise around its center, in radians.
fn chevron_down(color: Hsla, angle: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let center = bounds.center();
            let unit = bounds.size.width / 24.0;
            let (sin, cos) = angle.sin_cos();
            let at = |x: f32, y: f32| {
                // Lucide paths live on a 24x24 grid centered on (12, 12).
                let (dx, dy) = (x - 12.0, y - 12.0);
                point(
                    center.x + unit * (dx * cos - dy * sin),
                    center.y + unit * (dx * sin + dy * cos),
                )
            };
            let mut path = PathBuilder::stroke(unit * 2.0);
            path.move_to(at(6.0, 9.0));
            path.line_to(at(12.0, 15.0));
            path.line_to(at(18.0, 9.0));
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size_full()
}
