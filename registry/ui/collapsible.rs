use std::sync::Arc;

use gpui::{
    div, prelude::*, px, AnimationExt, AnyElement, App, ElementId, Pixels, SpringAnimation,
    SpringConfig, Window,
};

/// For [`Collapsible::animated`]: critically damped (damping = 2 * sqrt(stiffness)), so the
/// content grows and shrinks in about 200ms without bouncing, and a toggle mid-animation turns
/// around smoothly.
const HEIGHT_SPRING: SpringConfig = SpringConfig::new(625.0, 50.0, 1.0);

type OpenChangeHandler = Box<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// A section that shows or hides its content. The parent view owns `open` and updates it in
/// `on_open_change`. Children added with `.child(...)` stay visible; `.content(...)` is only
/// shown while open. Like shadcn's, it shows and hides at once unless made `animated`.
#[derive(IntoElement)]
pub struct Collapsible {
    id: ElementId,
    open: bool,
    trigger: Option<AnyElement>,
    children: Vec<AnyElement>,
    content: Vec<AnyElement>,
    animated: bool,
    on_open_change: Option<OpenChangeHandler>,
}

impl Collapsible {
    pub fn new(id: impl Into<ElementId>, open: bool) -> Self {
        Self {
            id: id.into(),
            open,
            trigger: None,
            children: Vec::new(),
            content: Vec::new(),
            animated: false,
            on_open_change: None,
        }
    }

    /// The element that toggles the section when clicked, e.g. a header row.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// Shown below the always-visible children while the section is open.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content.push(content.into_any_element());
        self
    }

    /// Slides the content open and closed by animating its height, e.g. for a trace row.
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    /// Receives the *next* open value.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Box::new(handler));
        self
    }
}

impl ParentElement for Collapsible {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Collapsible {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let open = self.open;
        let handler = self.on_open_change;

        // The content stays laid out while closed, clipped to no height, so its natural height
        // is known before it opens and the panel can grow from 0 to it.
        let instant = (!self.animated && open && !self.content.is_empty())
            .then(|| div().flex().flex_col().children(std::mem::take(&mut self.content)));
        let panel = (self.animated && !self.content.is_empty()).then(|| {
            let child_id =
                |name: &str| ElementId::NamedChild(Arc::new(self.id.clone()), name.into());
            let height =
                window.use_keyed_state(child_id("content-height"), cx, |_, _| None::<Pixels>);
            let measured = *height.read(cx);
            div()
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
                .child(div().flex_none().flex().flex_col().children(self.content))
                .with_spring(
                    child_id("content-spring"),
                    SpringAnimation::new(HEIGHT_SPRING).to(open),
                    move |this, phase| match measured {
                        // Fully open, the height is left to layout so content that grows (such
                        // as a nested collapsible opening) isn't clipped to last frame's size.
                        Some(_) if phase.0 >= 1.0 => this,
                        Some(full) => this.h(phase.interpolate_clamped(px(0.0), full)),
                        None if open => this,
                        None => this.h(px(0.0)),
                    },
                )
        });

        div()
            .flex()
            .flex_col()
            .when_some(self.trigger, |this, trigger| {
                this.child(
                    div()
                        .id(self.id)
                        .cursor_pointer()
                        .when_some(handler, |this, handler| {
                            this.on_click(move |_, window, cx| handler(&!open, window, cx))
                        })
                        .child(trigger),
                )
            })
            .children(self.children)
            .children(instant)
            .children(panel)
    }
}
