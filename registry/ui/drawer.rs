use std::{rc::Rc, time::Duration};

use gpui::{
    div, ease_out_quint, prelude::*, px, Animation, AnimationExt, AnyElement, App, ElementId,
    FontWeight, SharedString, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::dialog::{Modal, ModalPlacement};

const SLIDE: Duration = Duration::from_millis(300);
/// Content stays readable on wide windows, as in shadcn's `max-w-sm` drawer body.
const CONTENT_WIDTH: f32 = 384.0;

type OpenChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// A bottom sheet with a grab handle, rounded top corners and centered content.
/// The parent owns `open`. Drag-to-dismiss is not implemented: close with the scrim, Escape or
/// a footer button.
#[derive(IntoElement)]
pub struct Drawer {
    id: ElementId,
    open: bool,
    trigger: Option<AnyElement>,
    title: Option<SharedString>,
    description: Option<SharedString>,
    children: Vec<AnyElement>,
    footer: Option<AnyElement>,
    on_open_change: Option<OpenChangeHandler>,
}

impl Drawer {
    pub fn new(id: impl Into<ElementId>, open: bool) -> Self {
        Self {
            id: id.into(),
            open,
            trigger: None,
            title: None,
            description: None,
            children: Vec::new(),
            footer: None,
            on_open_change: None,
        }
    }

    /// Clicking this element asks the parent to open the drawer.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Receives the *next* open value.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for Drawer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Drawer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let viewport = window.viewport_size();
        let corner = theme.radius * 1.25;

        let panel = div()
            .relative()
            .flex()
            .flex_col()
            .items_center()
            .w(viewport.width)
            .max_h(viewport.height * 0.8)
            .rounded_tl(corner)
            .rounded_tr(corner)
            .border_t_1()
            .border_l_1()
            .border_r_1()
            .border_color(theme.border)
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().mt_4().w(px(100.0)).h(px(8.0)).rounded_full().bg(theme.muted))
            .child(
                div()
                    .w(px(CONTENT_WIDTH))
                    .flex()
                    .flex_col()
                    .when(self.title.is_some() || self.description.is_some(), |this| {
                        this.child(
                            div()
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap(px(6.0))
                                .p_4()
                                .when_some(self.title, |this, title| {
                                    this.child(div().font_weight(FontWeight::SEMIBOLD).child(title))
                                })
                                .when_some(self.description, |this, description| {
                                    this.child(
                                        div().text_sm().text_color(theme.muted_foreground).child(description),
                                    )
                                }),
                        )
                    })
                    .child(div().px_4().children(self.children))
                    .when_some(self.footer, |this, footer| {
                        this.child(div().flex().justify_center().gap_2().p_4().child(footer))
                    }),
            )
            .with_animation(
                "drawer-slide",
                Animation::new(SLIDE).with_easing(ease_out_quint()),
                move |panel, t| panel.top(viewport.height * (1.0 - t)),
            );

        Modal::new(self.id, self.open)
            .placement(ModalPlacement::Bottom)
            .when_some(self.trigger, |this, trigger| this.trigger(trigger))
            .when_some(self.on_open_change, |this, handler| {
                this.on_open_change(move |open, window, cx| handler(open, window, cx))
            })
            .panel(panel)
    }
}
