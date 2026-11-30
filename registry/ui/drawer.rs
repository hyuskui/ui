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

/// The window edge a [`Drawer`] slides in from.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum DrawerSide {
    Top,
    #[default]
    Bottom,
    Left,
    Right,
}

/// A sheet that slides up from the bottom (or another edge, see `side`) with a grab handle,
/// rounded inner corners and centered content.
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
    side: DrawerSide,
    modal: bool,
    close_on_outside_click: bool,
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
            side: DrawerSide::default(),
            modal: true,
            close_on_outside_click: true,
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

    /// The window edge the drawer slides in from. Only a bottom drawer shows the grab handle;
    /// left and right drawers fill the window's height at up to 384px wide.
    pub fn side(mut self, side: DrawerSide) -> Self {
        self.side = side;
        self
    }

    /// `false` leaves the page behind undimmed and clickable while the drawer is open. A click
    /// outside still closes it unless `close_on_outside_click(false)`.
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    /// `false` keeps the drawer open when the user clicks outside it; Escape and your own buttons
    /// still close it. Pair it with `modal(false)` to let people work on the page meanwhile.
    pub fn close_on_outside_click(mut self, close: bool) -> Self {
        self.close_on_outside_click = close;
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
        let side = self.side;
        let vertical = matches!(side, DrawerSide::Left | DrawerSide::Right);
        // Side drawers follow shadcn's w-3/4 sm:max-w-sm.
        let side_width = (viewport.width * 0.75).min(px(CONTENT_WIDTH));
        let content_width = if vertical { side_width } else { px(CONTENT_WIDTH) };

        let panel = div()
            .relative()
            .flex()
            .flex_col()
            .items_center()
            .border_color(theme.border)
            .bg(theme.background)
            .text_color(theme.foreground)
            .map(|this| match side {
                DrawerSide::Bottom => this
                    .w(viewport.width)
                    .max_h(viewport.height * 0.8)
                    .rounded_tl(corner)
                    .rounded_tr(corner)
                    .border_t_1()
                    .border_l_1()
                    .border_r_1()
                    .child(div().mt_4().w(px(100.0)).h(px(8.0)).rounded_full().bg(theme.muted)),
                DrawerSide::Top => this
                    .w(viewport.width)
                    .max_h(viewport.height * 0.8)
                    .rounded_bl(corner)
                    .rounded_br(corner)
                    .border_b_1()
                    .border_l_1()
                    .border_r_1(),
                DrawerSide::Left => this
                    .w(side_width)
                    .h(viewport.height)
                    .rounded_tr(corner)
                    .rounded_br(corner)
                    .border_r_1(),
                DrawerSide::Right => this
                    .w(side_width)
                    .h(viewport.height)
                    .rounded_tl(corner)
                    .rounded_bl(corner)
                    .border_l_1(),
            })
            .child(
                div()
                    .w(content_width)
                    .flex()
                    .flex_col()
                    .when(vertical, |this| this.flex_1())
                    .when(self.title.is_some() || self.description.is_some(), |this| {
                        this.child(
                            div()
                                .flex()
                                .flex_col()
                                .when(!vertical, |this| this.items_center())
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
                        this.child(
                            div()
                                .flex()
                                .gap_2()
                                .p_4()
                                // Side drawers pin the footer to the bottom edge, like a sheet.
                                .map(|this| if vertical { this.mt_auto().flex_col() } else { this.justify_center() })
                                .child(footer),
                        )
                    }),
            )
            .with_animation(
                ("drawer-slide", side as usize),
                Animation::new(SLIDE).with_easing(ease_out_quint()),
                move |panel, t| {
                    let rest = 1.0 - t;
                    match side {
                        DrawerSide::Bottom => panel.top(viewport.height * rest),
                        DrawerSide::Top => panel.top(-viewport.height * rest),
                        DrawerSide::Left => panel.left(-side_width * rest),
                        DrawerSide::Right => panel.left(side_width * rest),
                    }
                },
            );

        let placement = match side {
            DrawerSide::Top => ModalPlacement::Top,
            DrawerSide::Bottom => ModalPlacement::Bottom,
            DrawerSide::Left => ModalPlacement::Left,
            DrawerSide::Right => ModalPlacement::Right,
        };

        Modal::new(self.id, self.open)
            .placement(placement)
            .modal(self.modal)
            .close_on_outside_click(self.close_on_outside_click)
            .when_some(self.trigger, |this, trigger| this.trigger(trigger))
            .when_some(self.on_open_change, |this, handler| {
                this.on_open_change(move |open, window, cx| handler(open, window, cx))
            })
            .panel(panel)
    }
}
